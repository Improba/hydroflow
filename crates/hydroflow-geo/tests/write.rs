use std::io::Cursor;

use hydroflow_geo::{MapRaster, NO_DATA, write_map};
use hydroflow_model::{
    contract::{Count, Finite, Positive},
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs, RowOrder},
    study::{AxisOrder, Grid, MissingData, OriginCorner},
};
use tiff::{
    decoder::{Decoder, DecodingResult},
    tags::Tag,
};

fn grid(pixel_registration: PixelRegistration, row_order: RowOrder) -> Grid {
    Grid {
        columns: Count::new(3).unwrap(),
        rows: Count::new(2).unwrap(),
        origin_easting_m: Finite::new(700_000.0).unwrap(),
        origin_northing_m: Finite::new(6_600_000.0).unwrap(),
        origin_corner: match row_order {
            RowOrder::NorthToSouth => OriginCorner::NorthWest,
            RowOrder::SouthToNorth => OriginCorner::SouthWest,
        },
        pixel_registration,
        axis_order: AxisOrder::EastingNorthing,
        row_order,
        cell_width_m: Positive::new(5.0).unwrap(),
        cell_height_m: Positive::new(3.0).unwrap(),
        missing_data: MissingData::Reject,
    }
}

fn write(grid: &Grid, epsg: u32, values: &[Option<f64>]) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    write_map(
        &MapRaster {
            grid,
            crs: ProjectedCrs {
                epsg: EpsgCode::new(epsg).unwrap(),
            },
            description: "Maximum depth",
            unit: "m",
            values,
        },
        Cursor::new(&mut bytes),
    )
    .map_err(|error| error.to_string())?;
    Ok(bytes)
}

const VALUES: [Option<f64>; 6] = [Some(0.1), None, Some(2.0), Some(0.0), Some(5.5), None];

#[test]
fn rasters_carry_exact_values_and_their_place() {
    for (registration, corner) in [
        (PixelRegistration::CellCorner, [700_000.0, 6_600_000.0]),
        (PixelRegistration::CellCentre, [699_997.5, 6_600_001.5]),
    ] {
        let bytes = write(&grid(registration, RowOrder::NorthToSouth), 2154, &VALUES).unwrap();
        let mut file = Decoder::new(Cursor::new(&bytes[..])).unwrap();
        assert_eq!(file.dimensions().unwrap(), (3, 2));
        assert_eq!(
            file.get_tag_f64_vec(Tag::ModelPixelScaleTag).unwrap(),
            [5.0, 3.0, 0.0]
        );
        assert_eq!(
            file.get_tag_f64_vec(Tag::ModelTiepointTag).unwrap(),
            [0.0, 0.0, 0.0, corner[0], corner[1], 0.0]
        );
        assert_eq!(
            file.get_tag_u16_vec(Tag::GeoKeyDirectoryTag).unwrap(),
            [
                1, 1, 0, 4, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 2154, 3076, 0, 1, 9001
            ]
        );
        assert_eq!(file.get_tag_ascii_string(Tag::GdalNodata).unwrap(), "-9999");
        let DecodingResult::F64(samples) = file.read_image().unwrap() else {
            panic!("expected float64 samples");
        };
        assert_eq!(samples, VALUES.map(|value| value.unwrap_or(NO_DATA)));
    }
}

#[test]
fn rasters_reject_what_they_cannot_represent() {
    let north_up = grid(PixelRegistration::CellCorner, RowOrder::NorthToSouth);
    for (result, message) in [
        (write(&north_up, 2154, &VALUES[1..]), "size"),
        (write(&north_up, 102_110, &VALUES), "EPSG:102110"),
        (write(&north_up, 2154, &[Some(NO_DATA); 6]), "-9999"),
        (write(&north_up, 2154, &[Some(f64::NAN); 6]), "NaN"),
        (
            write(
                &grid(PixelRegistration::CellCorner, RowOrder::SouthToNorth),
                2154,
                &VALUES,
            ),
            "north-first",
        ),
    ] {
        let error = result.unwrap_err();
        assert!(error.contains(message), "{error}");
    }
}
