# Second avis contradictoire sur les seuils du lot R-B2

Le calcul utilise les moyennes de maille des modules analytiques en lecture seule. Les quatorze cas et les trois essais locaux sont détaillés dans [les résultats du second calcul](resultats/oracle-seuils-2.json).

## Contrôles de l’oracle

- Le débit imposé de 0,15 m²/s est retrouvé par le bilan de masse d’un pas. L’écart maximal vaut 1,86 × 10⁻¹⁵ m²/s, sur les deux côtés de la bande et dans les deux orientations.
- Le lac de cote 0,6 m, sur fond incliné et avec cette cote imposée aux deux extrémités, conserve sa hauteur à 1,12 × 10⁻¹⁶ m près et son débit à 8,92 × 10⁻¹⁶ m²/s près sur 200 pas.
- La bande avec front sec, Manning, débit imposé et sortie libre coïncide exactement avec la réduction 1D en hauteur et dans les deux composantes du débit après 72 pas dans chacune des orientations.
- A09 présente un écart relatif de vitesse de 4,574 × 10⁻³ après 100 pas, pour une tolérance de 10⁻¹². À l’état initial, le bilan de flux longitudinal donne environ zéro dans la première maille, contre 9,505 × 10⁻³ m²/s² dans la suivante, la valeur de `g h S`. Le frottement freine alors la première maille. L’ancienne reconstruction sur fond prolongé fournissait à l’amont la contribution de pente qui manque avec le flux physique de face. Un calcul diagnostique 1D qui ajoute explicitement cette contribution au bilan de la première maille, avant Manning, conserve la vitesse à 2,78 × 10⁻¹⁵ près sur 100 pas. Cette contribution nécessite une prescription de source de pente au bord. Le seuil proposé reste celui de l’invariant et les résultats nominaux suivent le bilan de face prescrit.

## Protocole de comparaison

Chaque bande est calculée selon les deux axes. La norme ou le maximum est évalué sur chaque rangée, puis le pire des huit résultats est retenu. Les invariants flottants utilisent le nombre maximal de pas des orientations. La cote initiale de l’eau est mesurée par rapport au point bas du fond. Les écarts de position et de Froude sont absolus par rapport à la cible.

Les sorties libres des ruptures, de la décroissance par frottement et de l’onde simple reprennent le choix du premier calcul. A08 démarre au repos à la cote aval du module, avec profondeur tronquée à zéro. Cette cote est construite au point physique de sortie puis convertie en profondeur sur le fond de la dernière maille. La topographie de Thacker est échantillonnée au centre des mailles. Pour a07 avec ressaut, seules les faces strictement en aval de la crête entrent dans le détecteur. Pour a08, le détecteur parcourt les faces intérieures. En cas d’égalité, il retient la première face.

La recherche stationnaire contrôle les deux variations L1 relatives tous les 10 s en réduction 1D. La durée retenue est inscrite dans le JSON du cas. Les simulations de bande repartent de l’état initial et atteignent cette durée sans raccourcir de pas aux instants de sondage. Les dégradations reprennent la même durée nominale. Le témoin de flux multiplie par 1,05 la pression dans HLLC. Les faces ouvertes continuent d’appliquer leur flux physique.

## Sort des quatre objections

| Objection du premier calcul | Verdict | Motif |
|---|---|---|
| Échelles des invariants exacts | Levée | Les échelles proviennent de l’état initial. Les deux lacs peuvent être contrôlés en débit avec `H sqrt(g H)`, et les invariants sans dimension avec l’unité. Les comptes et la partie négative de hauteur ont une borne nulle. |
| Tolérance d’a09 dépendante de l’arrondi | Levée | La tolérance est désormais indépendante du bruit mesuré. Le second calcul révèle une objection distincte et bloquante. Le bilan de bord rompt le point fixe. |
| Instants incompatibles pour a07 | Levée | La spécification délègue désormais l’instant à l’oracle. Le tableau ci-dessous donne les durées calculées, inscrites avec les résultats de chaque cas. |
| Mauvaise branche d’a07 transcritique | Levée | Le départ au repos à la cote de 0,66 m en amont et à sec en aval conduit à un aval torrentiel. L’entrée reste à débit imposé et la sortie reste libre pendant tout le calcul. |

| Cas stationnaire | Premier contrôle sous 10⁻¹⁰ | Instant retenu |
|---|---:|---:|
| a07 fluviale | 330 s | 400 s |
| a07 transcritique | 100 s | 100 s |
| a07 ressaut | 610 s | 700 s |
| a08 MacDonald | 710 s | 800 s |

## Branche transcritique et positions de ressaut

Le Froude de la dernière maille vaut 1,88092 pour une cible de 1,88982. Les comparaisons portent sur les huit rangées. L’erreur L1 de hauteur est de 0,044214 m², pour 0,036398 m² en fluvial et 0,034132 m² avec ressaut. Les trois erreurs L1 sont du même ordre de grandeur.

| Ressaut | Cible (m) | Face retenue (m) | Écart en mailles | Statut |
|---|---:|---:|---:|---|
| a07 ressaut | 11,6656 | 11,625 | 0,3249 | critère de deux tiers satisfait |
| a08 | 66,6667 | 66,5 | 0,3333 | critère de deux tiers satisfait |

## Garde-fou et nouveaux constats

Le garde-fou est satisfait dans les 8 cas à niveau d’erreur. Chacun rejette au moins un témoin parmi Audusse, le seuil sec de 10⁻³ m et la pression HLLC altérée.
Sept seuils individuels laissent passer les quatre témoins. Le tableau les signale par « Non ». La position du ressaut d’a07 en fait partie. Le témoin de pression franchit en revanche la borne de hauteur du même cas.

Les écarts maximaux de débit dans les mailles des deux a07 sans ressaut s’élèvent à 0,0265 et 0,0178 m²/s. Les métriques comparent les moyennes des mailles. Le bilan stationnaire impose la constance du flux de masse aux faces, qui utilise aussi la reconstruction et le solveur numérique.

Pour a10, le CFL réduit ramène l’erreur relative de débit de 8,44 % à 4,32 %. La pression HLLC altérée la porte à 16,42 % et franchit la borne de 13 %. Le choix du CFL réduit sert ici de sensibilité temporelle.

## Essais locaux

- L01 donne 0,78 pour Stoker et 0,6317 pour Ritter entre les deux grilles les plus fines.
- L03 reprend l’entrée supercritique de hauteur 0,02 m et de débit 0,01 m²/s comme état de face, avec pente de 21 %. Les ordres successifs de Xia valent 1,008, 1,006, 1,004 et 1,003.
- L04 reprend les huit rapports `r = h/(S dx)` du premier calcul. Le plus grand écart relatif de vitesse parmi les rapports valides vaut 0,3397.
- L04 produit une hauteur négative pour les rapports 0,05, 0,1, 0,2, 0,5, 1 et 2, dans les deux orientations et avant le centième pas. La réduction 1D reproduit ces échecs dans la dernière maille. Les huit états initiaux sont supercritiques, avec un Froude entre 1,65 et 33,0, et le protocole impose un niveau à l’aval. Le JSON donne le premier pas invalide et la hauteur minimale, avec une valeur finale et un seuil indisponibles pour ces rapports.

## Tableau final des seuils

La borne flottante arrondit `10 × N_pas × 2,2 × 10⁻¹⁶ × échelle` à la puissance de dix supérieure. Toutes les valeurs sont des maxima admissibles, sauf l’ordre d’a12 qui est une borne inférieure. Pour le ressaut et le Froude, le tableau donne l’écart à la cible. Un seuil est discriminant lorsqu’au moins un des quatre témoins le franchit. Les invariants hors des cas à niveau d’erreur et a12 sont indiqués comme hors essai de discrimination.

| Cas | Métrique | Oracle | Seuil | Base | Règle | Discriminant |
|---|---|---:|---:|---|---|---|
| a01 | `max-surface-deviation` | 1,33227e-15 | 1e-11 | floating-point | Borne flottante arrondie | Hors essai |
| a01 | `max-discharge` | 1,23002e-14 | 1e-11 | floating-point | Borne flottante arrondie | Hors essai |
| a02 | `max-surface-deviation` | 1,33227e-15 | 1e-11 | floating-point | Borne flottante arrondie | Hors essai |
| a02 | `max-discharge` | 1,28113e-14 | 1e-11 | floating-point | Borne flottante arrondie | Hors essai |
| a02 | `min-depth` | 0 | 0 | floating-point | Zéro exact | Hors essai |
| a03 | `volume-drift` | 1,8057e-16 | 1e-11 | floating-point | Borne flottante arrondie | Hors essai |
| a03 | `min-depth` | 0 | 0 | floating-point | Zéro exact | Hors essai |
| a04 | `asymmetry-transpose` | 0 | 1e-12 | floating-point | Borne flottante arrondie | Hors essai |
| a04 | `asymmetry-mirror-x` | 0 | 1e-12 | floating-point | Borne flottante arrondie | Hors essai |
| a04 | `asymmetry-mirror-y` | 0 | 1e-12 | floating-point | Borne flottante arrondie | Hors essai |
| a05 | `l1-depth` | 0,000163682 | 0,00025 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a05 | `l1-discharge` | 2,6225e-05 | 4e-05 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a05 | `transposition` | 0 | 1e-14 | floating-point | Borne flottante arrondie | Non |
| a06 | `l1-depth` | 0,000186314 | 0,00028 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, sec 10⁻³ m, pression HLLC |
| a06 | `l1-discharge` | 3,43764e-05 | 5,2e-05 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, sec 10⁻³ m, pression HLLC |
| a06 | `transposition` | 0 | 1e-14 | floating-point | Borne flottante arrondie | Non |
| a06 | `min-depth` | 0 | 0 | floating-point | Zéro exact | Non |
| a07 fluviale | `l1-depth` | 0,0363976 | 0,055 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a07 fluviale | `max-discharge-deviation` | 0,0265249 | 0,04 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a07 ressaut | `l1-depth` | 0,0341319 | 0,052 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a07 ressaut | `jump-position` | 0,0406184 | 0,125 | oracle | Une maille | Non |
| a07 transcritique | `l1-depth` | 0,0442135 | 0,067 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a07 transcritique | `max-discharge-deviation` | 0,01785 | 0,027 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a07 transcritique | `outlet-froude` | 0,00889115 | 0,014 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, Audusse, pression HLLC |
| a08 | `l1-depth` | 0,303633 | 0,46 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a08 | `jump-position` | 0,166667 | 0,5 | oracle | Une maille | Oui, pression HLLC |
| a09 | `velocity-relative-error` | 0,00457391 | 1e-12 **(échec nominal)** | floating-point | Borne flottante arrondie | Hors essai |
| a10 | `discharge-relative-error` | 0,084379 | 0,13 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, pression HLLC |
| a10 | `sign-changes` | 0 | 0 | floating-point | Zéro exact | Non |
| a11 | `l1-depth` | 0,0178953 | 0,027 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, Audusse |
| a11 | `l1-discharge-x` | 0,0121121 | 0,019 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, Audusse |
| a11 | `l1-discharge-y` | 0,0161981 | 0,025 | oracle | 1,5 × erreur, arrondi supérieur à deux chiffres | Oui, Audusse |
| a11 | `volume-drift` | 1,44751e-16 | 1e-12 | floating-point | Borne flottante arrondie | Non |
| a11 | `min-depth` | 0 | 0 | floating-point | Zéro exact | Non |
| a12 | `order-depth` | 0,932351 | 0,8 | theory | 1 − 0,2 | Hors essai |

## Coût total

Le nominal des quatorze cas représente **171 751 888 mises à jour**. Au débit de 20 millions par seconde et par fil, cela donne 8,59 s sur un fil, 4,29 s sur deux fils à charge égale et 4,3 s en répartissant les cas indivisibles par coût décroissant. Le budget de 30 s et le plafond du corpus de 300 millions de mises à jour sont respectés. La génération complète avec stationnarité, variantes et essais locaux a pris 627 s.

Accord du contradicteur sur les seuils du corpus : non, objections bloquantes : le bilan de bord rompt le point fixe d’a09 et l’erreur nominale dépasse la tolérance flottante ; rôle : contradicteur ; modèle : Codex (GPT-6) ; date : 2026-12-29.
