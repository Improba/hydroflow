//! Ordre de convergence observé, tel que le verdict d'une métrique `order` le calculera
//! en D1 (protocole, section 1).
//!
//! `grids` donne le nombre de mailles par axe dans la direction raffinée (taille linéaire),
//! strictement croissant. Pour chaque couple de grilles voisines, l'ordre vaut
//! `log(e_gros / e_fin) / log(n_fin / n_gros)` ; la valeur de la métrique est le minimum
//! de ces ordres, si bien qu'une seule grille qui contredit la convergence fait échouer la
//! série. Une erreur nulle ou non finie rend le calcul invalide, sans cas particulier.

// Le moteur n'existe pas encore : la fonction est éprouvée par ses tests et servira en D1.
#![cfg_attr(not(test), allow(dead_code))]

/// Nombre minimal de grilles d'une série de convergence.
pub const MIN_GRIDS: usize = 3;

/// Ordre observé d'une série : le minimum des ordres entre grilles voisines.
pub fn observed_order(grids: &[i64], errors: &[f64]) -> Result<f64, String> {
    if grids.len() != errors.len() {
        return Err(format!(
            "{} grilles pour {} erreurs : une erreur par grille",
            grids.len(),
            errors.len()
        ));
    }
    if grids.len() < MIN_GRIDS {
        return Err(format!(
            "{MIN_GRIDS} grilles au moins, {} données",
            grids.len()
        ));
    }
    if grids[0] <= 0 || grids.windows(2).any(|w| w[0] >= w[1]) {
        return Err("les grilles doivent être des entiers positifs strictement croissants".into());
    }
    if let Some(e) = errors.iter().find(|e| !(e.is_finite() && **e > 0.0)) {
        return Err(format!(
            "erreur {e} nulle, négative ou non finie : calcul invalide"
        ));
    }
    let orders = grids.windows(2).zip(errors.windows(2)).map(|(n, e)| {
        let log_refinement = (((n[1] - n[0]) as f64) / (n[0] as f64)).ln_1p();
        (e[0].ln() - e[1].ln()) / log_refinement
    });
    Ok(orders.fold(f64::INFINITY, f64::min))
}

/// Verdict d'une série contre un seuil `min` : faux si le calcul est invalide.
pub fn passes(grids: &[i64], errors: &[f64], min: f64) -> bool {
    min.is_finite() && min > 0.0 && observed_order(grids, errors).is_ok_and(|p| p >= min)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRIDS: [i64; 3] = [100, 200, 400];

    #[test]
    fn serie_d_ordre_deux_acceptee() {
        let p = observed_order(&GRIDS, &[0.04, 0.01, 0.0025]).unwrap();
        assert!((p - 2.0).abs() < 1e-12, "{p}");
        assert!(passes(&GRIDS, &[0.04, 0.01, 0.0025], 1.8));
    }

    #[test]
    fn temoin_contre_exemple_du_contradicteur_refuse() {
        let errors = [0.01, 1.0, 0.25];
        let p = observed_order(&GRIDS, &errors).unwrap();
        assert!(
            p < 0.0,
            "ordre {p} : la grille 200 contredit la convergence"
        );
        assert!((p + 6.643856189774724).abs() < 1e-9, "{p}");
        assert!(!passes(&GRIDS, &errors, 1.8));
    }

    #[test]
    fn erreur_nulle_ou_non_finie_invalide() {
        for bad in [0.0, f64::NAN, f64::INFINITY, -0.1] {
            assert!(
                observed_order(&GRIDS, &[0.04, bad, 0.0025]).is_err(),
                "{bad}"
            );
            assert!(!passes(&GRIDS, &[0.04, bad, 0.0025], 1.8));
        }
    }

    #[test]
    fn grilles_mal_formees_invalides() {
        assert!(
            observed_order(&[100, 200], &[0.04, 0.01]).is_err(),
            "deux grilles"
        );
        assert!(observed_order(&[100, 400, 200], &[0.04, 0.01, 0.02]).is_err());
        assert!(observed_order(&GRIDS, &[0.04, 0.01]).is_err());
    }
}
