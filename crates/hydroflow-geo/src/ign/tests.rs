use std::io::Cursor;

use tiff::{
    encoder::{Compression, TiffEncoder, colortype::Gray32Float},
    tags::Tag,
};

use super::*;

const WEST: (u16, u16) = (1003, 6275);
const EAST: (u16, u16) = (1004, 6275);

fn synthetic_tile(x: f64, values: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = TiffEncoder::new(Cursor::new(&mut bytes))
        .unwrap()
        .with_compression(Compression::Lzw);
    let mut image = encoder.new_image::<Gray32Float>(2000, 2000).unwrap();
    let tags = image.encoder();
    let keys: [u16; 28] = [
        1, 1, 0, 6, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 2154, 3076, 0, 1, 9001, 4096, 0, 1,
        5720, 4099, 0, 1, 9001,
    ];
    tags.write_tag(Tag::GeoKeyDirectoryTag, &keys[..]).unwrap();
    tags.write_tag(Tag::ModelPixelScaleTag, &[0.5_f64, 0.5, 0.0][..])
        .unwrap();
    tags.write_tag(
        Tag::ModelTiepointTag,
        &[0.0_f64, 0.0, 0.0, x, 6275000.25, 0.0][..],
    )
    .unwrap();
    tags.write_tag(Tag::GdalNodata, "-9999").unwrap();
    image.write_data(values).unwrap();
    bytes
}

fn pin_fixture(tile: &mut RegisteredTile, bytes: &[u8]) {
    tile.bytes = bytes.len();
    tile.options.expected_sha256 = Some(crate::digest(bytes).unwrap());
}

fn seam_extent() -> Extent {
    // All four sides need a different inward snap. The western output
    // column straddles the native seam at x = 1003999.75.
    Extent {
        min_easting_m: 1003999.1,
        min_northing_m: 6274997.9,
        max_easting_m: 1004001.4,
        max_northing_m: 6275000.4,
    }
}

#[test]
fn clips_and_averages_registered_cells_across_the_tile_seam() {
    let mut west_values = vec![10.0; TILE_CELLS * TILE_CELLS];
    west_values[TILE_CELLS * 2 - 1] = 30.0;
    let west = synthetic_tile(1002999.75, &west_values);
    let mut east_values = vec![90.0; TILE_CELLS * TILE_CELLS];
    east_values[0] = 50.0;
    east_values[TILE_CELLS] = 70.0;
    east_values[TILE_CELLS * 2] = -9999.0;
    let east = synthetic_tile(1003999.75, &east_values);

    let load = |extent| {
        let mut tiles = catalogue::registered().unwrap();
        pin_fixture(tiles.get_mut(&WEST).unwrap(), &west);
        pin_fixture(tiles.get_mut(&EAST).unwrap(), &east);
        let mut reads = 0;
        let result = AreaPlan::new(extent, 1.0, tiles)
            .unwrap()
            .read(
                Some(BedDeclaration::Assumption {
                    description: hydroflow_model::contract::Label::new(
                        "Use the fixture as the bed",
                    )
                    .unwrap(),
                }),
                |tile| {
                    reads += 1;
                    if tile.path().contains("_1003_6275_") {
                        Ok(west.clone())
                    } else {
                        assert!(tile.path().contains("_1004_6275_"));
                        Ok(east.clone())
                    }
                },
            )
            .unwrap();
        assert_eq!(reads, 2);
        result
    };

    let result = load(seam_extent());
    assert_eq!(
        result.grid_extent,
        Extent {
            min_easting_m: 1003999.25,
            min_northing_m: 6274998.25,
            max_easting_m: 1004001.25,
            max_northing_m: 6275000.25,
        }
    );
    let AreaSamples::Incomplete { grid, elevations_m } = result.samples else {
        panic!("source gap was filled");
    };
    assert_eq!(grid.pixel_registration, PixelRegistration::CellCorner);
    assert_eq!(
        elevations_m,
        [
            Some((10.0 + 30.0 + 50.0 + 70.0) / 4.0),
            Some(90.0),
            None,
            Some(90.0)
        ]
    );
    assert_eq!(result.quality.missing_cells.get(), 1);
    let gap = result.quality.missing_extent.unwrap();
    assert_eq!((gap.first_row.get(), gap.first_column.get()), (1, 0));
    assert_eq!(
        result.transformations,
        [
            TerrainTransformation::MosaicTiles,
            TerrainTransformation::ClipToExtent,
            TerrainTransformation::BlockAverage,
        ]
    );

    let mut clean_extent = seam_extent();
    clean_extent.min_northing_m = 6274999.25;
    let result = load(clean_extent);
    let AreaSamples::Complete { domain } = result.samples else {
        panic!("clean capture must provide a study domain");
    };
    let hydroflow_model::study::Terrain::Grid { elevation_m } = domain.terrain else {
        panic!("capture returned an invalid terrain type");
    };
    assert_eq!(
        elevation_m.into_iter().map(Finite::get).collect::<Vec<_>>(),
        [40.0, 90.0],
    );
    let metadata = domain.terrain_metadata.unwrap();
    assert_eq!(metadata.provenance.len(), 2);
    assert_eq!(
        metadata.provenance[0].input_sha256,
        crate::digest(&west).unwrap()
    );
    assert!(
        metadata.provenance[0]
            .transformations
            .contains(&TerrainTransformation::BlockAverage)
    );
    assert!(metadata.provenance[0].source_url.is_some());
}

#[test]
fn rejects_partial_coverage_even_where_clipping_would_drop_the_gap() {
    let mut tiles = catalogue::registered().unwrap();
    tiles.remove(&EAST);
    let extent = Extent {
        min_easting_m: 1003998.75,
        max_easting_m: 1003999.8,
        ..seam_extent()
    };
    assert!(
        AreaPlan::new(extent, 1.0, tiles)
            .unwrap_err()
            .to_string()
            .contains("outside registered")
    );
}

#[test]
fn a_round_kilometre_comes_back_to_the_edge_of_the_coverage() {
    let extent = Extent {
        min_easting_m: 1004000.0,
        min_northing_m: 6273000.0,
        max_easting_m: 1005000.0,
        max_northing_m: 6274000.0,
    };
    let kept = AreaPlan::registered(extent, 0.5).unwrap().grid_extent;
    assert_eq!(
        (kept.min_northing_m, kept.max_easting_m),
        (6273000.25, 1004999.75)
    );
}

#[test]
fn rejects_inconsistent_raster_position_even_when_bytes_match_the_pin() {
    let values = vec![1.0; TILE_CELLS * TILE_CELLS];
    let wrong = synthetic_tile(1003000.0, &values);
    let mut tiles = catalogue::registered().unwrap();
    pin_fixture(tiles.get_mut(&WEST).unwrap(), &wrong);
    let extent = Extent {
        min_easting_m: 1003998.25,
        max_easting_m: 1003999.25,
        ..seam_extent()
    };
    let error = AreaPlan::new(extent, 1.0, tiles)
        .unwrap()
        .read(None, |_| Ok(wrong.clone()))
        .unwrap_err();
    assert!(error.to_string().contains("pinned IGN WMS grid"));
}
