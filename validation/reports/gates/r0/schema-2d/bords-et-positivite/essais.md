# Essais des bords ouverts et de la positivité

Le [rapport de calcul](results.json) provient d'un prototype jetable de Codex, exécuté le 29 décembre 2026 en binaire64. La [fiche 2D](../../../../../../docs/science/models/shallow-water-2d.md), sections 5.6 et 6, porte les formules. Le calcul ne qualifie aucun moteur. Pour cette reprise, second fournisseur : non disponible (V4).

## Méthode

- `regimes` reprend le contre-exemple du [second refus](../relecture-fiches/RELECTURE-FICHES-2.txt). Pour `h_i = 1` et `un_i = 5 c_i`, l'ancien calcul au niveau `h_b = 6,25` donne `h⁺ = 1 - 0,9 (12,5 - 5)/(6 + 2,5/100)`. On teste les rejets dans l'ordre suivant. Deux niveaux opposés à des intérieurs torrentiels, intérieur critique, deux traces non fluviales (niveau, débit), trois états inactifs (intérieur sec, intérieur au seuil, trace au seuil), deux entrées torrentielles incompatibles (intérieur, trace). Les flux de niveau sont donnés en repère sortant pour un retour, un arrêt puis une sortie. Les débits imposés sont comparés bit à bit à la donnée et au produit après division.
- `positivity` confronte la majoration de chaque débit à quatre niveaux imposés autour d'une maille. Les deux composantes de vitesse réduite sont indépendantes et uniformes entre -1 et 1. Pour chaque face, on tire `J/c_b` entre 1 et 3. Le rapport des côtés est log-uniforme de `1e-3` à `1e3`. Les vitesses tangentielles sont prolongées pour cet essai. Les maxima directionnels incluent les traces. Le test exige la borne de chaque face et une fraction vidée au plus égale à 1 à la limite du pas.
- `balance` applique le schéma HLLC avec reconstruction de surface, murs latéraux, `g = 9,81`, `C = 0,9` et seuil de hauteur `1e-6 m`. A09 part du débit unitaire 1 et de la hauteur normale sur une pente de 0,001, avec `n = 0,03`. La bande de 50 par 4 mailles carrées de 2 m est suivie sur 100 pas. Le témoin sans source de pente doit dépasser la tolérance d'invariant de `1e-12` fixée par le corpus. On vérifie ensuite les directions +x, +y, -x et -y. Les taux au premier pas avant frottement concernent la première, la deuxième et la dernière maille de la première rangée.
- Pour le lac au repos, la cote est 2 m, le terrain monte de 0 à 1 m par pas de 0,25 m sur cinq mailles. Le témoin ajoute `g h max(0,d)` sans condition de surface et doit rompre le repos dès le premier pas. La correction limitée est testée pendant 500 pas. Les échelles du contrôle d'arrondi sont `H = 2 m` et `H sqrt(g H)`, avec le facteur `10 N_pas 2,2e-16`. L'essai complémentaire à huit rapports impose la hauteur normale de 1 m, `dx = 2 m`, `S = r/2` et l'entrée torrentielle, dans les deux sens en x. Il illustre uniquement la propriété discrète, hors du domaine physique aux grandes pentes.
- `interface` compare les flux de quantité de mouvement intégrés à hauteur constante de 1 m pour deux demi-intervalles à 4 et 8 m²/s et le débit moyen de 6 m²/s. Un autre historique à 4, 1 puis 4 m²/s met en défaut un contrôle limité aux extrémités. Les autres contre-exemples 1D (tarage, ressaut remontant, face lente) sont dans la [sortie de la seconde relecture](../relecture-fiches/resultats-2.txt).

## Marche émergée

Le [complément sur les rives](shore.json) confronte l'ancienne reconstruction et l'évaluation directe de la pression contre une marche sèche. Sur une pente affine, `db = 0`. Avec une lame de 1 m devant une marche de `2^54` m, `dz - hG` est arrondi à `dz` en binaire64. Le témoin à grande échelle isole la perte complète de cette différence. Un autre emploie une lame de `1,001e-6` m et une marche de 1 000 m. L'essai porte sur les deux sens et deux vitesses. Un calcul en fractions exactes fait varier la hauteur, la marche et le saut interpolé, y compris au seuil de débordement. Cette branche a été ajoutée après les essais précédents, qui n'utilisent pas cette simplification.

## Rejeu

Les programmes se trouvent hors dépôt dans `conception/essais/science/`. Les commandes suivantes, depuis ce répertoire, produisent les sorties sur la sortie standard sans écraser d'archive. Les versions et les empreintes des programmes de reprise figurent dans les deux rapports JSON. Les tirages utilisent `numpy.random.default_rng`. L'empreinte SHA-256 du programme de la seconde relecture est `d191082304ff42b247687168cc930e8c851af86e53552a7699854e06aeeddf24`. Sa sortie a été comparée octet par octet à l'original.

```sh
HYDROFLOW_LOT=R-A1 .venv/bin/python -B relecture-fiches/controles_fiches_2.py
HYDROFLOW_LOT=R-A1 .venv/bin/python -B bords-et-positivite/check_faces.py
HYDROFLOW_LOT=R-A1 .venv/bin/python -B bords-et-positivite/check_shore.py
```
