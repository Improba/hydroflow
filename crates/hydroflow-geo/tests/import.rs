use std::{
    io::{Cursor, Write},
    path::PathBuf,
};

use hydroflow_geo::{
    HorizontalReference, MAX_INPUT_BYTES, NoDataMarker, SourceDate, TerrainImportOptions,
    TerrainTransformation, VerticalReference, import_terrain,
};
use hydroflow_model::{
    contract::{Count, Label},
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs},
    manifest::Sha256,
};
use tiff::{
    encoder::{Compression, TiffEncoder, colortype::Gray32Float},
    tags::Tag,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const KEYS: [[u16; 4]; 6] = [
    [1024, 0, 1, 1],
    [1025, 0, 1, 1],
    [3072, 0, 1, 2154],
    [3076, 0, 1, 9001],
    [4096, 0, 1, 5720],
    [4099, 0, 1, 9001],
];

fn options() -> TerrainImportOptions {
    TerrainImportOptions {
        source: Label::new("Synthetic survey").unwrap(),
        licence: Label::new("CC0-1.0").unwrap(),
        source_date: SourceDate::new("2026-01-03").unwrap(),
        vertical_reference: None,
        expected_sha256: None,
    }
}

fn tiff(keys: &[[u16; 4]], marker: Option<&str>, samples: [f32; 6]) -> Vec<u8> {
    tiff_with(keys, marker, samples, Compression::Uncompressed, |_| {})
}

type Tags<'image, 'output> = tiff::encoder::DirectoryEncoder<
    'image,
    Cursor<&'output mut Vec<u8>>,
    tiff::encoder::TiffKindStandard,
>;

fn tiff_with(
    keys: &[[u16; 4]],
    marker: Option<&str>,
    samples: [f32; 6],
    compression: Compression,
    extra: impl FnOnce(&mut Tags<'_, '_>),
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut writer = TiffEncoder::new(Cursor::new(&mut bytes))
        .unwrap()
        .with_compression(compression);
    let mut image = writer.new_image::<Gray32Float>(3, 2).unwrap();
    let tags = image.encoder();
    let keys: Vec<u16> = [1, 1, 0, keys.len() as u16]
        .into_iter()
        .chain(keys.iter().flatten().copied())
        .collect();
    tags.write_tag(Tag::GeoKeyDirectoryTag, &keys[..]).unwrap();
    tags.write_tag(Tag::ModelPixelScaleTag, &[2.0_f64, 3.0, 0.0][..])
        .unwrap();
    tags.write_tag(
        Tag::ModelTiepointTag,
        &[1.0_f64, 1.0, 0.0, 102.0, 197.0, 0.0][..],
    )
    .unwrap();
    if let Some(marker) = marker {
        tags.write_tag(Tag::GdalNodata, marker).unwrap();
    }
    extra(tags);
    image.write_data(&samples).unwrap();
    bytes
}

fn zip(name: &str, data: &[u8], method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file(
            name,
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
    writer.write_all(data).unwrap();
    writer.finish().unwrap().into_inner()
}

#[test]
fn reports_corner_registration_provenance_and_gaps() {
    let bytes = tiff(
        &KEYS,
        Some(" -9999"),
        [6.0, -9999.0, 12.0, -9999.0, 4.0, 1.0],
    );
    let imported = import_terrain(&bytes, &options()).unwrap();
    let grid = &imported.report.grid;
    assert_eq!((grid.columns.get(), grid.rows.get()), (3, 2));
    assert_eq!(
        (grid.origin_easting_m.get(), grid.origin_northing_m.get()),
        (100.0, 200.0)
    );
    assert_eq!(
        (grid.cell_width_m.get(), grid.cell_height_m.get()),
        (2.0, 3.0)
    );
    assert_eq!(grid.pixel_registration, PixelRegistration::CellCorner);
    assert_eq!(imported.report.horizontal_epsg.get(), 2154);
    assert_eq!(imported.report.vertical_epsg.get(), 5720);
    assert_eq!(
        imported.elevations_m,
        [Some(6.0), None, Some(12.0), None, Some(4.0), Some(1.0)]
    );
    let quality = &imported.report.quality;
    assert_eq!(
        (quality.valid_cells.get(), quality.missing_cells.get()),
        (4, 2)
    );
    assert_eq!(quality.rows_with_missing_cells.get(), 2);
    let missing = quality.missing_extent.as_ref().unwrap();
    assert_eq!(
        (missing.first_column.get(), missing.last_column.get()),
        (0, 1)
    );
    assert_eq!((missing.first_row.get(), missing.last_row.get()), (0, 1));
    assert_eq!(quality.min_elevation_m.unwrap().get(), 1.0);
    assert_eq!(quality.max_elevation_m.unwrap().get(), 12.0);
    assert_eq!(
        imported.report.provenance.transformations,
        [TerrainTransformation::MapNoDataToMissing]
    );
    assert_eq!(
        imported.report.provenance.input_sha256,
        imported.report.provenance.raster_sha256
    );
    let crs = ProjectedCrs {
        epsg: EpsgCode::new(2154).unwrap(),
    };
    assert!(
        imported
            .into_domain(crs, bed_assumption())
            .unwrap_err()
            .to_string()
            .contains("missing cells")
    );
}

fn bed_assumption() -> hydroflow_model::study::BedDeclaration {
    hydroflow_model::study::BedDeclaration::Assumption {
        description: Label::new("Use the fixture elevations as the bed").unwrap(),
    }
}

#[test]
fn preserves_point_registration_and_validates_study_crs() {
    let mut keys = KEYS;
    keys[1][3] = 2;
    let bytes = tiff(&keys, None, [1.0; 6]);
    let imported = || import_terrain(&bytes, &options()).unwrap();
    let crs = |code| ProjectedCrs {
        epsg: EpsgCode::new(code).unwrap(),
    };
    let domain = imported().into_domain(crs(2154), bed_assumption()).unwrap();
    assert_eq!(
        domain.grid.pixel_registration,
        PixelRegistration::CellCentre
    );
    assert_eq!(
        (
            domain.grid.origin_easting_m.get(),
            domain.grid.origin_northing_m.get()
        ),
        (100.0, 200.0)
    );
    let metadata = domain.terrain_metadata.unwrap();
    assert_eq!(metadata.bed, bed_assumption());
    assert_eq!(metadata.provenance, [imported().report.provenance]);
    let error = imported()
        .into_domain(crs(32631), bed_assumption())
        .unwrap_err();
    assert!(error.to_string().contains("study uses EPSG:32631"));
}

#[test]
fn checks_projected_reference_vertical_evidence_and_units_separately() {
    let mut opts = options();
    let bytes = tiff(&KEYS[..4], None, [3.0; 6]);
    let error = import_terrain(&bytes, &opts).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("source-backed vertical reference")
    );
    opts.vertical_reference = Some(VerticalReference {
        epsg: Count::new(5720).unwrap(),
        evidence: Label::new("Synthetic survey specification").unwrap(),
    });
    assert_eq!(
        import_terrain(&bytes, &opts)
            .unwrap()
            .report
            .provenance
            .vertical_reference,
        opts.vertical_reference
    );

    for (key, value, message) in [
        (0, 2, "projected horizontal CRS"),
        (1, 0, "PixelIsArea"),
        (2, 5698, "unsupported projected CRS"),
        (3, 9002, "metre horizontal units"),
        (4, 2154, "unsupported vertical CRS"),
        (5, 9002, "metre elevation units"),
    ] {
        let mut keys = KEYS;
        keys[key][3] = value;
        assert!(
            import_terrain(&tiff(&keys, None, [3.0; 6]), &opts)
                .unwrap_err()
                .to_string()
                .contains(message)
        );
    }
}

#[test]
fn rejects_conflicting_geometry_and_duplicate_keys() {
    let bytes = tiff_with(&KEYS, None, [3.0; 6], Compression::Uncompressed, |tags| {
        tags.write_tag(Tag::ModelTransformationTag, &[0.0_f64; 16][..])
            .unwrap();
    });
    assert!(
        import_terrain(&bytes, &options())
            .unwrap_err()
            .to_string()
            .contains("ModelTransformationTag")
    );
    let keys = [KEYS.as_slice(), &[KEYS[0]]].concat();
    let bytes = tiff(&keys, None, [3.0; 6]);
    assert!(
        import_terrain(&bytes, &options())
            .unwrap_err()
            .to_string()
            .contains("duplicate GeoKey")
    );
}

#[test]
fn decodes_lzw_and_packbits_and_explicitly_rejects_tiff_deflate() {
    let samples = [-3.0, 5.0, -9999.0, 6.0, 0.0, 4.0];
    for compression in [Compression::Lzw, Compression::Packbits] {
        let bytes = tiff_with(&KEYS, Some("-9999"), samples, compression, |_| {});
        assert_eq!(
            import_terrain(&bytes, &options()).unwrap().elevations_m,
            [Some(-3.0), Some(5.0), None, Some(6.0), Some(0.0), Some(4.0)],
        );
    }
    let bytes = tiff_with(&KEYS, None, samples, Compression::Uncompressed, |tags| {
        tags.write_tag(Tag::Compression, 8_u16).unwrap();
    });
    let error = import_terrain(&bytes, &options()).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("compression: Deflate (code 8). Save the file again")
    );
}

#[test]
fn nan_requires_a_marker_and_all_missing_has_no_elevation_range() {
    let bytes = tiff(&KEYS, None, [f32::NAN; 6]);
    assert!(
        import_terrain(&bytes, &options())
            .unwrap_err()
            .to_string()
            .contains("nonfinite value")
    );
    let bytes = tiff(&KEYS, Some("nan"), [f32::NAN; 6]);
    let report = import_terrain(&bytes, &options()).unwrap().report;
    assert_eq!(report.quality.no_data, Some(NoDataMarker::Nan));
    assert_eq!(report.quality.valid_cells.get(), 0);
    assert_eq!(report.quality.missing_cells.get(), 6);
    assert_eq!(report.quality.min_elevation_m, None);
    assert_eq!(report.quality.max_elevation_m, None);
}

#[test]
fn zip_checks_member_paths_kinds_and_fingerprints() {
    let raster = tiff(&KEYS, None, [4.0; 6]);
    let plain = import_terrain(&raster, &options()).unwrap();
    for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let bytes = zip("data/tile.tif", &raster, method);
        let imported = import_terrain(&bytes, &options()).unwrap();
        assert_eq!(imported.elevations_m, plain.elevations_m);
        assert_eq!(
            imported.report.provenance.raster_sha256,
            plain.report.provenance.raster_sha256
        );
        assert_ne!(
            imported.report.provenance.input_sha256,
            plain.report.provenance.input_sha256
        );
        assert_eq!(
            imported.report.provenance.archive_member.unwrap().as_str(),
            "data/tile.tif"
        );
        assert_eq!(
            imported.report.provenance.transformations,
            [TerrainTransformation::ExtractZipMember]
        );
    }
    for name in [
        "../escape.tif",
        "/absolute.tif",
        "sub\\..\\escape.tif",
        "C:/escape.tif",
    ] {
        let bytes = zip(name, &raster, CompressionMethod::Stored);
        assert!(
            import_terrain(&bytes, &options())
                .unwrap_err()
                .to_string()
                .contains("safe relative path")
        );
    }
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .add_symlink("link.tif", "outside.tif", SimpleFileOptions::default())
        .unwrap();
    let bytes = writer.finish().unwrap().into_inner();
    assert!(
        import_terrain(&bytes, &options())
            .unwrap_err()
            .to_string()
            .contains("regular file")
    );

    let mut wrong = options();
    wrong.expected_sha256 = Some(Sha256::new(&"0".repeat(64)).unwrap());
    assert!(
        import_terrain(&raster, &wrong)
            .unwrap_err()
            .to_string()
            .contains("SHA-256 mismatch")
    );
}

#[test]
fn rejects_oversized_sources_members_and_cell_counts() {
    let large = vec![0; MAX_INPUT_BYTES + 1];
    assert!(
        import_terrain(&large, &options())
            .unwrap_err()
            .to_string()
            .contains("input exceeds")
    );
    let zip = zip("large.tif", &large, CompressionMethod::Deflated);
    assert!(
        import_terrain(&zip, &options())
            .unwrap_err()
            .to_string()
            .contains("decompressed bytes")
    );

    let mut bytes = tiff(&KEYS, None, [0.0; 6]);
    // Replace the classic little-endian ImageWidth IFD scalar, keeping the pixels small.
    let ifd = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(bytes[ifd..ifd + 2].try_into().unwrap()) as usize;
    let width = bytes[ifd + 2..ifd + 2 + count * 12]
        .chunks_exact_mut(12)
        .find(|entry| entry[..2] == 256_u16.to_le_bytes())
        .unwrap();
    width[8..].copy_from_slice(&9_000_000_u32.to_le_bytes());
    assert!(
        import_terrain(&bytes, &options())
            .unwrap_err()
            .to_string()
            .contains("8000000 cells")
    );
}

#[test]
#[ignore = "requires the registered Reyran extract in the offline data cache"]
fn reproduces_registered_reyran_extract() {
    let path = PathBuf::from(
        std::env::var_os("HYDROFLOW_REYRAN_TILE").expect("set HYDROFLOW_REYRAN_TILE"),
    );
    let bytes = std::fs::read(path).unwrap();
    let expected =
        Sha256::new("1b2466d4ed99e5cce0826ca0832155006f197f6af46bc49d09206e138eb5a95e").unwrap();
    let options = TerrainImportOptions {
        source: Label::new("IGN, LiDAR HD; registered Reyran gorge tile 1003-6275").unwrap(),
        licence: Label::new("Licence Ouverte 2.0").unwrap(),
        source_date: SourceDate::new("2025-03-13").unwrap(),
        vertical_reference: Some(VerticalReference {
            epsg: Count::new(5720).unwrap(),
            evidence: Label::new("data/manifest.toml, reyran-gorge").unwrap(),
        }),
        expected_sha256: Some(expected.clone()),
    };
    let first = import_terrain(&bytes, &options).unwrap();
    let second = import_terrain(&bytes, &options).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.report.provenance.input_sha256, expected);
    assert_eq!(
        first.report.provenance.horizontal_reference,
        HorizontalReference::IgnLambert93Citation
    );
    let grid = &first.report.grid;
    assert_eq!((grid.columns.get(), grid.rows.get()), (2000, 2000));
    assert_eq!(
        (grid.origin_easting_m.get(), grid.origin_northing_m.get()),
        (1_002_999.75, 6_275_000.25)
    );
    assert_eq!(
        (grid.cell_width_m.get(), grid.cell_height_m.get()),
        (0.5, 0.5)
    );
    assert_eq!(grid.pixel_registration, PixelRegistration::CellCorner);
    // Independently measured by GDAL in validation/reports/gates/r0/e2-rasters.json.
    assert_eq!(first.report.quality.missing_cells.get(), 0);
    assert_eq!(
        first.report.quality.min_elevation_m.unwrap().get(),
        26.62645149230957
    );
    assert_eq!(
        first.report.quality.max_elevation_m.unwrap().get(),
        253.28372192382812
    );
}
