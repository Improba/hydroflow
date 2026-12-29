# Lire les rasters IGN en Rust

Proposition E2, point O5. Accord ciblé du contradicteur GPT-6.2 Sol sur les chiffres et les témoins, second fournisseur : non disponible.

**Question.** Peut-on lire les dalles et les extraits du Reyran sans bibliothèque native ?
Les [mesures](../../../validation/reports/gates/r0/e2-rasters.json) comparent les valeurs à GDAL 3.13.4
dans une image figée. L’extrait et la dalle de 50 cm concordent pour les trois lecteurs.

| Lecteur | Valeurs identiques | Lectures fausses | Refus |
|---|---:|---:|---:|
| tiff 0.11.3 | 33 | 0 | 6 |
| geotiff-reader 0.12.0 | 37 | 1 | 1 |
| wbgeotiff 0.1.2 | 14 | 18 | 7 |

Le décompte exclut la valeur volontairement altérée. La comparaison des métadonnées est séparée.
Sur des tuiles creuses, le deuxième lecteur modifie plus de 16 millions de valeurs.

**Choix proposé.** Retenir tiff pour les profils éprouvés. Vérifier séparément les géoclés,
l’origine au bord ou au centre du pixel, les unités et la valeur d’absence. Refuser toute ambiguïté.
Le repère composé 5698 n’est pas reconnu à l’identique. Un code horizontal ne prouve pas le repère vertical.
Conserver une empreinte par entrée et un test comparatif sur le relief. Le binaire musl se construit.

**Limites.** LERC, LZMA et Zstandard sont refusés dans la configuration essayée.
Le débit de lecture n’est pas établi. Rouvrir si une source indispensable échoue.
Le repli serait une conversion native isolée du calcul et de la CI courante.
