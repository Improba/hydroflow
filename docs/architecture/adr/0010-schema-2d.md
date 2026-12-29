# 0010. Schéma numérique du modèle 2D

**Statut** Proposée (point ouvert O1, à trancher à la porte R0). Numéro provisoire, à recaler à la fusion.

## Contexte

Le modèle 2D doit être prouvé cas par cas, sans relecteur humain, et ne pas fermer la voie de la carte graphique (cap CAP-1). L'hypothèse de départ (flux HLLC, reconstruction d'Audusse et al., CFL 0,5) a été instruite par trois moyens indépendants : sources lues, oracle écrit par le contradicteur d'après les articles, essais chiffrés. Formules : [fiche du modèle](../../science/models/shallow-water-2d.md). Sources : [bibliographie](../../science/bibliography.md). Mesures : `validation/reports/gates/r0/schema-2d/`.

## Décision

- Volumes finis d'ordre 1 sur grille cartésienne uniforme, une maille par pixel du terrain, inconnues `h`, `qx`, `qy` au centre, double précision sur processeur.
- Flux HLLC ; HLL gardé comme second flux pour les tests croisés. Vitesses d'onde : extrêmes des `u ± c` des deux états, bornés par zéro.
- Reconstruction de surface de Xia et al. (`xia2017srm`), qui remplace celle d'Audusse et al. ; cette dernière reste le témoin de comparaison.
- Frottement de Manning implicite, en solution fermée, après l'étape de flux (`xia2018friction`).
- Euler explicite. Pas de temps calculé sur l'état courant : `dt = C / (ax/dx + ay/dy)`, `ax` et `ay` maxima de `abs(u) + c` et `abs(v) + c` sur toutes les mailles, bords compris ; `C` au plus 1, 0,9 par défaut.
- Conditions aux limites par invariants de Riemann. Seuil de hauteur sèche : convention de calcul, 1e-6 m par défaut, étudiée par un cas de sensibilité.

## Pourquoi

- La reconstruction d'Audusse et celle de Chen et Noelle ne captent que `1 - r/2` de la force de pente (`r` : marche de fond par maille divisée par la hauteur d'eau) : la vitesse d'un écoulement uniforme est sous-estimée de 5 % à `r = 0,2` et de 29 % à `r = 1`. Résultat publié (`chen2017reconstruction`), retrouvé par deux écritures indépendantes à 4e-13 près. La reconstruction de surface rend la vitesse exacte aux huit rapports essayés, de 0,05 à 20, et son erreur sur une lame mince à 21 % de pente est divisée par deux à chaque raffinement, là où Chen et Noelle ne converge pas de 50 à 400 mailles.
- En 2D non fractionné, la hauteur reste positive si `dt (ax/dx + ay/dy) <= 1`, et cette limite est atteinte : démontré, contrôlé par 400 000 tirages et par optimisation, relu par le contradicteur. Avec les vitesses de lit sec `u ± 2c`, un pas calculé aux centres rend la hauteur négative ; avec les vitesses retenues, le maximum aux centres majore les vitesses des faces, et l'erreur sur quatre ruptures est plus faible de 0,2 à 2,5 %.
- Tout est explicite et local (une maille et ses quatre voisines, plus une différence de fond précalculée par face), sans itération : le portage sur carte graphique, la simple précision et le saut des zones sèches restent possibles (point ouvert O9).

## Écarté

Roe augmenté (plus long à prouver ; c'est le flux du code tiers de référence, donc une famille différente pour les comparaisons) ; ordre 2 (point ouvert O8, essai erreur contre coût en D1) ; grilles adaptatives ou non structurées (valeur par défaut V14) ; schémas sans solveur de Riemann et inertie locale (pas de chocs) ; schémas implicites.

## Ce qui reste à prouver, en D1

Positivité et stabilité en 2D avec HLLC sur le moteur ; oscillations de la reconstruction de surface en transitoire (cuve parabolique : sa variation totale dépasse celle d'Audusse à certains instants, pour une erreur six fois plus faible après cinq périodes) ; débit sur un fond rugueux sous-résolu (les trois reconstructions le surestiment d'un facteur 1,6 à 7) ; écart entre simple et double précision. Ces points sont des cas du corpus et des [limites publiées](../../science/limits.md).

Accord du contradicteur : conditionnel, sous réserve des points ci-dessus ; rôle : contradicteur ; modèle : GPT-6 (Codex) ; essais du 29 décembre 2026 ; décision relue : à refaire sur ce texte.
