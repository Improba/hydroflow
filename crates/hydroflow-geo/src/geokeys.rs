use std::{collections::BTreeMap, io::Cursor};

use hydroflow_model::{contract::Count, coordinates::PixelRegistration};
use tiff::{decoder::Decoder, tags::Tag};

use crate::{HorizontalReference, TerrainError, VerticalReference};

pub const MODEL: u16 = 1024;
pub const RASTER: u16 = 1025;
const CITATION: u16 = 1026;
pub const PROJECTED_CRS: u16 = 3072;
pub const PROJECTED_UNITS: u16 = 3076;
const VERTICAL_CRS: u16 = 4096;
const VERTICAL_UNITS: u16 = 4099;
pub const METRE: u16 = 9001;
const LAMBERT_93: u16 = 2154;
const NGF_IGN69: u16 = 5720;
pub const USER_DEFINED: u16 = 32767;

pub struct References {
    pub horizontal_epsg: Count,
    pub horizontal_reference: HorizontalReference,
    pub vertical_epsg: Count,
    pub registration: PixelRegistration,
}

enum Key<'a> {
    Code(u16),
    Text(&'a str),
    Number(f64),
}

struct Keys<'a>(BTreeMap<u16, Key<'a>>);

impl Keys<'_> {
    fn code(&self, id: u16) -> Result<Option<u16>, TerrainError> {
        match self.0.get(&id) {
            None => Ok(None),
            Some(Key::Code(value)) => Ok(Some(*value)),
            _ => Err(TerrainError::new(format!(
                "GeoKey {id} must be a scalar code"
            ))),
        }
    }
}

pub fn read(
    decoder: &mut Decoder<Cursor<&[u8]>>,
    declaration: Option<&VerticalReference>,
) -> Result<References, TerrainError> {
    let raw = decoder.get_tag_u16_vec(Tag::GeoKeyDirectoryTag)?;
    let doubles = decoder
        .find_tag(Tag::GeoDoubleParamsTag)?
        .map(tiff::decoder::ifd::Value::into_f64_vec)
        .transpose()?
        .unwrap_or_default();
    let text = decoder
        .find_tag(Tag::GeoAsciiParamsTag)?
        .map(tiff::decoder::ifd::Value::into_string)
        .transpose()?
        .unwrap_or_default();
    let keys = parse(&raw, &doubles, &text)?;

    if keys.code(MODEL)? != Some(1) {
        return Err(TerrainError::new(
            "GeoKey 1024 must identify a projected horizontal CRS",
        ));
    }
    let registration = match keys.code(RASTER)? {
        Some(1) => PixelRegistration::CellCorner,
        Some(2) => PixelRegistration::CellCentre,
        _ => {
            return Err(TerrainError::new(
                "GeoKey 1025 must identify PixelIsArea or PixelIsPoint registration",
            ));
        }
    };
    if keys.code(PROJECTED_UNITS)? != Some(METRE) {
        return Err(TerrainError::new(
            "GeoKey 3076 must declare metre horizontal units",
        ));
    }
    let horizontal_reference = match keys.code(PROJECTED_CRS)? {
        Some(LAMBERT_93) => {
            validate_lambert93_keys(&keys)?;
            HorizontalReference::EpsgGeoKey
        }
        Some(USER_DEFINED) => {
            validate_ign_lambert93(&keys)?;
            HorizontalReference::IgnLambert93Citation
        }
        Some(code) => {
            return Err(TerrainError::new(format!(
                "GeoKey 3072 has unsupported projected CRS EPSG:{code}"
            )));
        }
        None => {
            return Err(TerrainError::new(
                "GeoKey 3072 must identify the projected CRS",
            ));
        }
    };

    let vertical = keys.code(VERTICAL_CRS)?;
    if let Some(code) = vertical
        && code != NGF_IGN69
    {
        return Err(TerrainError::new(format!(
            "GeoKey 4096 has unsupported vertical CRS code {code}"
        )));
    }
    if let Some(reference) = declaration
        && reference.epsg.get() != u32::from(NGF_IGN69)
    {
        return Err(TerrainError::new(format!(
            "terrain vertical reference EPSG:{} is unsupported or conflicts with GeoKey 4096",
            reference.epsg.get()
        )));
    }
    let units = keys.code(VERTICAL_UNITS)?;
    if let Some(units) = units
        && units != METRE
    {
        return Err(TerrainError::new(
            "GeoKey 4099 does not identify metre elevation units",
        ));
    }
    if declaration.is_none() && (vertical.is_none() || units.is_none()) {
        return Err(TerrainError::new(
            "terrain is missing a vertical CRS or metre elevation units; supply a source-backed vertical reference",
        ));
    }

    Ok(References {
        horizontal_epsg: Count::new(u32::from(LAMBERT_93))?,
        horizontal_reference,
        vertical_epsg: Count::new(u32::from(NGF_IGN69))?,
        registration,
    })
}

fn parse<'a>(raw: &[u16], doubles: &[f64], text: &'a str) -> Result<Keys<'a>, TerrainError> {
    let invalid =
        || TerrainError::new("invalid or unsupported GeoKeyDirectoryTag header or length");
    let [1, 1, 0 | 1, count, entries @ ..] = raw else {
        return Err(invalid());
    };
    let size = usize::from(*count) * 4;
    let (entries, padding) = entries.split_at_checked(size).ok_or_else(invalid)?;
    // The pinned IGN WMS tiles pad the directory with one zero entry.
    if !matches!(padding, [] | [0, 0, 0, 0]) || !text.is_ascii() {
        return Err(invalid());
    }
    let mut keys = BTreeMap::new();
    for &[id, location, count, offset] in entries.as_chunks::<4>().0 {
        let start = usize::from(offset);
        let end = start + usize::from(count);
        let key = match (location, count) {
            (0, 1) => Some(Key::Code(offset)),
            (34736, 1) => doubles
                .get(start)
                .copied()
                .filter(|n| n.is_finite())
                .map(Key::Number),
            (34737, 1..) => text
                .get(start..end)
                .and_then(|value| value.strip_suffix('|'))
                .filter(|value| {
                    !value.is_empty() && !value.bytes().any(|b| b.is_ascii_control() || b == b'|')
                })
                .map(Key::Text),
            _ => None,
        }
        .ok_or_else(|| {
            TerrainError::new(format!(
                "GeoKey {id} has an invalid or unsupported encoding"
            ))
        })?;
        if keys.insert(id, key).is_some() {
            return Err(TerrainError::new(format!("duplicate GeoKey {id}")));
        }
    }
    Ok(Keys(keys))
}

fn is_common_key(id: u16, key: &Key<'_>) -> bool {
    match (id, key) {
        (
            MODEL | RASTER | PROJECTED_CRS | PROJECTED_UNITS | VERTICAL_CRS | VERTICAL_UNITS,
            Key::Code(_),
        ) => true,
        (CITATION | 2049 | 3073 | 4097, Key::Text(text)) => match text.strip_prefix("EPSG:") {
            None => true,
            Some(code) => {
                code == match id {
                    2049 => "4171",
                    4097 => "5720",
                    _ => "2154",
                }
            }
        },
        _ => false,
    }
}

fn validate_lambert93_keys(keys: &Keys<'_>) -> Result<(), TerrainError> {
    for (&id, key) in &keys.0 {
        if !is_common_key(id, key)
            && !matches!(
                (id, key),
                (2048, Key::Code(4171)) | (2052, Key::Code(METRE)) | (2054, Key::Code(9102))
            )
        {
            return Err(TerrainError::new(format!(
                "GeoKey {id} conflicts with or is unsupported for EPSG:2154 and EPSG:5720"
            )));
        }
    }
    Ok(())
}

fn validate_ign_lambert93(keys: &Keys<'_>) -> Result<(), TerrainError> {
    // The registered IGN WMS export declares a user-defined projection, so
    // accept its EPSG citation only alongside the pinned Lambert-93 keys.
    const CODES: &[(u16, u16)] = &[
        (2048, USER_DEFINED),
        (2050, USER_DEFINED),
        (2051, USER_DEFINED),
        (2052, METRE),
        (2054, 9102),
        (2056, USER_DEFINED),
        (3074, USER_DEFINED),
        (3075, 8),
    ];
    const PARAMETERS: &[(u16, f64)] = &[
        (3078, 49.0),
        (3079, 44.0),
        (3084, 3.0),
        (3085, 46.5),
        (3086, 700_000.0),
        (3087, 6_600_000.0),
    ];
    if !matches!(keys.0.get(&CITATION), Some(Key::Text("EPSG:2154"))) {
        return Err(TerrainError::new(
            "user-defined GeoKey 3072 needs the registered IGN EPSG:2154 citation",
        ));
    }
    for &(id, expected) in CODES {
        if keys.code(id)? != Some(expected) {
            return Err(TerrainError::new(format!(
                "GeoKey {id} differs from the registered IGN Lambert-93 profile"
            )));
        }
    }
    for &(id, expected) in PARAMETERS {
        if !matches!(keys.0.get(&id), Some(Key::Number(value)) if *value == expected) {
            return Err(TerrainError::new(format!(
                "GeoKey {id} differs from the registered IGN Lambert-93 profile"
            )));
        }
    }
    for (&id, key) in &keys.0 {
        if !is_common_key(id, key)
            && !CODES.iter().any(|&(code, _)| code == id)
            && !PARAMETERS.iter().any(|&(code, _)| code == id)
        {
            return Err(TerrainError::new(format!(
                "GeoKey {id} is unsupported for the registered IGN Lambert-93 profile"
            )));
        }
    }
    Ok(())
}
