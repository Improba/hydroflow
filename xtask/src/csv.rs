//! CSV de référence : en-tête, une mesure par ligne et champs entre guillemets.

use crate::fsguard;
use std::path::Path;

pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn read(root: &Path, file: &str) -> Result<Self, String> {
        let bytes = fsguard::read_confined(root, file)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| format!("{file} : CSV non UTF-8"))?;
        Self::parse(text).map_err(|err| format!("{file} : {err}"))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let records = text
            .trim_start_matches('\u{feff}')
            .lines()
            .enumerate()
            .filter(|(_, s)| !s.trim().is_empty() && !s.trim_start().starts_with('#'));
        let mut records =
            records.map(|(i, s)| record(s).map_err(|err| format!("ligne CSV {} : {err}", i + 1)));
        let columns = records.next().ok_or("aucun en-tête CSV")??;
        let mut rows = Vec::new();
        for row in records {
            let row = row?;
            if row.len() != columns.len() {
                return Err(
                    "un relevé n'a pas le même nombre de colonnes que l'en-tête CSV".into(),
                );
            }
            rows.push(row);
        }
        if rows.is_empty() {
            return Err("aucune mesure après l'en-tête CSV".into());
        }
        Ok(Self { columns, rows })
    }

    pub fn check_probe(&self, file: &str, column: &str) -> Result<(), String> {
        let mut matching = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, name)| *name == column);
        let Some((index, _)) = matching.next() else {
            return Err(format!(
                "la colonne « {column} » ne figure pas dans l'en-tête de {file} ({})",
                self.columns.join(", ")
            ));
        };
        if matching.next().is_some() {
            return Err(format!(
                "la colonne « {column} » figure plusieurs fois dans l'en-tête de {file}"
            ));
        }
        if self.rows.iter().any(|r| number(&r[index]).is_none()) {
            return Err(format!(
                "{file} : la colonne « {column} » contient une mesure non numérique ou non finie"
            ));
        }
        Ok(())
    }
}

fn record(line: &str) -> Result<Vec<String>, &'static str> {
    let mut chars = line.chars().peekable();
    let mut fields = Vec::new();
    loop {
        let mut field = String::new();
        if chars.next_if_eq(&'"').is_some() {
            loop {
                match chars.next() {
                    Some('"') if chars.next_if_eq(&'"').is_some() => field.push('"'),
                    Some('"') => break,
                    Some(ch) => field.push(ch),
                    None => return Err("champ entre guillemets non fermé"),
                }
            }
        } else {
            while let Some(c) = chars.next_if(|&c| c != ',') {
                if c == '"' {
                    return Err("guillemet à l'intérieur d'un champ non cité");
                }
                field.push(c);
            }
        }
        fields.push(field);
        match chars.next() {
            Some(',') => {}
            None => return Ok(fields),
            _ => return Err("caractère après un champ entre guillemets"),
        }
    }
}

fn number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Deux séries ayant les mêmes abscisses et bornant le même observable.
pub fn check_envelope(lower: &Table, upper: &Table) -> Result<(), String> {
    if lower.columns.len() != 2
        || lower.columns != upper.columns
        || lower.columns[0].is_empty()
        || lower.columns[1].is_empty()
        || lower.columns[0] == lower.columns[1]
        || lower.rows.len() != upper.rows.len()
    {
        return Err("les bornes CSV exigent deux colonnes nommées (abscisse, valeur) et le même en-tête et nombre de relevés".into());
    }
    let mut previous = f64::NEG_INFINITY;
    for (lo, hi) in lower.rows.iter().zip(&upper.rows) {
        let [Some(x), Some(low), Some(y), Some(high)] = [
            number(&lo[0]),
            number(&lo[1]),
            number(&hi[0]),
            number(&hi[1]),
        ] else {
            return Err("les valeurs des bornes CSV doivent être des nombres finis".into());
        };
        if x != y || x <= previous {
            return Err(format!(
                "les abscisses des bornes CSV doivent être identiques et strictement croissantes ({x}, {y})"
            ));
        }
        if low > high {
            return Err(format!(
                "bornes inversées à l'abscisse {x} : {low} > {high}"
            ));
        }
        previous = x;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_tete_de_sonde_csv() {
        let quoted = Table::parse("time_s,\"depth_m,filtered\"\n0,2\n").unwrap();
        assert!(quoted.check_probe("ref.csv", "depth_m").is_err());
        assert!(quoted.check_probe("ref.csv", "depth_m,filtered").is_ok());
        let duplicate = Table::parse("time_s,depth_m,\"depth_m\"\n0,2,2\n").unwrap();
        assert!(duplicate.check_probe("ref.csv", "depth_m").is_err());
        assert!(Table::parse("time_s,depth_m\n").is_err());
        let broken = Table::parse("time_s,depth_m\n0,NaN\n").unwrap();
        assert!(broken.check_probe("ref.csv", "depth_m").is_err());
    }

    #[test]
    fn bornes_alignees_et_ordonnees() {
        let lower = Table::parse("x,h\n0,1\n1,2").unwrap();
        let upper = Table::parse("x,h\n0,2\n1,2").unwrap();
        assert!(check_envelope(&lower, &upper).is_ok());
        assert!(
            check_envelope(&upper, &lower)
                .unwrap_err()
                .contains("bornes inversées")
        );
        let shifted = Table::parse("x,h\n0,2\n2,2").unwrap();
        assert!(
            check_envelope(&lower, &shifted)
                .unwrap_err()
                .contains("abscisses")
        );
    }
}
