# Premier affichage du champ du Reyran

**Prototype non validé, retenue fictive sur le relief actuel.** Ce champ ne reconstitue pas
l’accident de 1959. Ne pas l’utiliser pour une décision. Les hauteurs maximales ne correspondent
pas au même instant.

| Scène plane | Globe vu à la verticale | Carte et surcouche |
|---|---|---|
| [three.js](three.png) | [CesiumJS](cesium.png) | [MapLibre GL JS et deck.gl](deck.png) |

Les [versions, empreintes et effectifs](captures.json) proviennent du même chargement local
dans Chrome, sans service externe. Le fond est le MNT LiDAR HD de l’IGN, vol de juin 2022,
Licence Ouverte 2.0. Les hauteurs proviennent du jeu jetable du fil vertical.

- Les deux tableaux bruts contiennent chacun 400 × 600 valeurs flottantes 32 bits en petit-boutiste.
  La ligne zéro est au sud. La retourner à l’affichage. Les 130 valeurs absentes sont distinctes du sec.
- L’emprise en Lambert-93 désigne les bords des pixels. Le premier centre est à 2,5 m de chaque bord.
  La texture commune utilise un ombrage de terrain et cinq classes d’eau au-dessus de 1 cm.
- La scène plane place la grille dans le repère local. Les deux autres vues approchent le
  rectangle autour du centre géographique. Elles ne constituent pas une preuve de recalage
  topographique. La reprojection de tous les coins et la convergence des méridiens restent à vérifier.
- Cesium demandait sa feuille de style pour redimensionner la vue, faute de quoi une partie
  du champ était coupée. La trace d’absence sur la bordure ouest doit aussi être traitée
  explicitement dans le calcul.

Ce premier affichage ne départage pas les moteurs. Les mesures d’animation, les coupes, les
sondes et l’essai dans l’enveloppe de bureau relèvent d’E1.
