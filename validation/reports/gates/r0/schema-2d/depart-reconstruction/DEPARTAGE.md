# Départage des reconstructions, lot R-A1, étape 4

Les mesures sont en unités SI, avec le débit par unité de largeur. L’erreur L1 est l’intégrale discrète de l’écart absolu aux moyennes de maille, sauf pour la cuve où la référence est échantillonnée aux centres. La batterie se rejoue avec `OPENBLAS_NUM_THREADS=1 ../.venv/bin/python batterie.py --processus 7`. Les valeurs complètes et les arrêts sont consignés dans [batterie.json](resultats/batterie.json) et [journal.txt](resultats/journal.txt). Les dérivations et les coûts par face figurent dans [LECTURES.md](LECTURES.md).

## Protocole

- T1 emploie 120 mailles sur 30 m, deux îles et des murs réfléchissants. Les maxima de quantité de mouvement et d’écart de cote dans les mailles initialement mouillées sont relevés sur les 1 000 pas.
- T2 fixe la pente à 2 %, la profondeur à 1 cm et $n=0{,}033$. Les états sont périodiques et le fond de la cellule fantôme est décalé de la chute totale du domaine. Les vitesses sont mesurées à 100 s, avec contrôle de la variation entre 95 et 100 s. T3 reprend le cas fourni et ses conditions aux bords jusqu’à 10 s.
- T4 compare les trois états entre eux à 200, 400 et 800 mailles. T5 part au repos selon SWASHES. À l’entrée, le débit imposé complète l’invariant sortant $u-2c$. À l’aval fluvial, la hauteur imposée complète $u+2c$. Une sortie torrentielle est extrapolée. Le ressaut est la traversée de $Fr=1$ vers le régime fluvial en aval du sommet. Les valeurs sont relevées à 200 s, avec un contrôle à 190 s. [SWASHES v7, §3.1](https://arxiv.org/pdf/1110.0288v7)
- T6 utilise une pente moyenne à 5 %, une profondeur moyenne de 0,1 m et $n=0{,}033$. Les deux grilles de 32 et 512 mailles échantillonnent le même fond affine par morceaux aux centres. La dent, continue à son retour, monte sur trois quarts de sa période de 0,4 m et descend sur le dernier quart. L’amplitude est la différence crête-creux de la dent ajoutée à la pente moyenne. Les débits sont suivis sur les cinq dernières secondes d’un calcul de 80 s.
- T7 perturbe les cellules mouillées entre 13 et 14 m par 1 % de leur profondeur. La TV spatiale est la somme des sauts absolus de la perturbation de cote relative au lac au repos, mesurée tous les 0,1 s jusqu’à 10 s. La grille de 960 mailles donne une série native et une série ramenée à 120 mailles par moyenne. Le JSON donne aussi le cumul temporel des différences absolues moyennées en espace, aux mêmes dates.
- T8 emploie la cuve sans frottement de Lu, centrée sur $[-5000,5000]$ m, à 100 m de résolution. La solution corrigée s’écrit $h=\max(0,h_0-h_0((x-X(t))/a)^2)$ avec $X(t)=-(B/\omega)\cos(\omega t)$ et $\omega=\sqrt{2gh_0}/a$. La période calculée avec $g=9{,}81$ vaut 1 345,71 s. L’essai principal prend les ondes (b) et ramène le débit à zéro dans les mailles en dessous du seuil de Lu de $10^{-10}$ m, sans retirer d’eau. Les variantes conservent le sec strict avec (b) et testent (a) avec le seuil de Lu. L’excès de TV sur le cœur, défini par $h_{\mathrm{exact}}\ge 1$ m, retranche à la TV l’écart absolu de cote entre ses extrémités. Il vaut zéro pour un profil monotone. Les profils, les extrema sur le mouillé et sur le cœur ainsi que la TV sur tout le domaine sont dans le JSON. [Lu et al.](https://agupubs.onlinelibrary.wiley.com/doi/pdf/10.1002/2017WR021563), [réponse de Xia et al.](https://agupubs.onlinelibrary.wiley.com/doi/pdf/10.1002/2017WR021696)
- T9 utilise les mêmes 200 tirages pour chaque reconstruction, sur 48 mailles périodiques de 0,25 m, avec des marches de fond, des zones sèches, des vitesses initiales des deux signes et $n\in[0{,}015,0{,}08]$. La dérive donnée est le maximum absolu sur les pas effectués, et le fichier contient les dérives finales par tirage. T10 mesure les erreurs à 6 s et les dépassements des extrema exacts ponctuels de $h$ et de $q$ à cette date, en comparant les valeurs numériques par maille.

## Synthèse

| Essai et métrique | Audusse | Chen-Noelle | Xia SRM |
|---|---:|---:|---:|
| T1. Max `abs(q)`, max écart de cote, min h | 4,57e-15 / 6,66e-16 / 0 | 3,01e-15 / 4,44e-16 / 0 | 4,13e-15 / 1,33e-15 / 0 |
| T2. Vitesse / vitesse normale pour r = 0,05, 0,2, 0,5, 1, 2, 4, 10, 20 | 0,9874 / 0,9487 / 0,8660 / 0,7071 / 0,5000 / 0,3536 / 0,2236 / 0,1581 | 0,9874 / 0,9487 / 0,8660 / 0,7071 / 0,8660 / 0,9354 / 0,9747 / 0,9874 | 1,0000 aux huit rapports |
| T3. L1(h) de 50 à 800 mailles, par doublement | 3,77e-3 / 2,68e-3 / 1,70e-3 / 9,13e-4 / 4,28e-4 | 8,69e-5 / 1,56e-4 / 4,18e-4 / 6,03e-4 / 4,26e-4 | 4,76e-5 / 2,54e-5 / 1,32e-5 / 6,75e-6 / 3,41e-6 |
| T4. Max entre candidats, h et q, Stoker et Ritter | 0 / 0 | 0 / 0 | 0 / 0 |
| T5. Fluvial, L1(h), 200 / 400 | 0,03637 / 0,01825 | 0,03637 / 0,01825 | 0,03640 / 0,01824 |
| T5. Sans choc, L1(h), 200 / 400 | 0,06111 / 0,03085 | 0,06111 / 0,03085 | 0,04421 / 0,02169 |
| T5. Avec choc, L1(h), 200 / 400 | 0,03339 / 0,01808 | 0,03339 / 0,01808 | 0,03465 / 0,01855 |
| T6. Amplitude 0,5 h, débit grossier / débit fin / ratio | 0,09571 / 0,05873 / 1,630 | 0,09571 / 0,05873 / 1,630 | 0,09651 / 0,05892 / 1,638 |
| T6. Amplitude 2 h, débit grossier / débit fin / ratio | 0,01642 / 0,002202 / 7,454 | 0,01642 / 0,002240 / 7,329 | 0,01646 / 0,002207 / 7,459, relevé transitoire grossier |
| T7. Max TV spatiale, grille grossière / fine ramenée à la grossière / fine native | 0,01991 / 0,02656 / 0,02775 | 0,01991 / 0,02656 / 0,02775 | 0,02389 / 0,02972 / 0,03209 |
| T8. Ondes (b) avec seuil, excès de TV sur le cœur à 250,75 s / 500,65 s / T / 5T | 0 / 0,539 / 0 / 0,557 | 0 / 0,484 / 0 / 0,565 | 0 / 0,653 / 0,908 / 0,370 |
| T8. Ondes (b) en sec strict, temps atteint | 5T | Arrêt à 908,97 s | Arrêt à 3 332,36 s |
| T9. Trajectoires complètes / min h / non-finis / dérive max du volume | 200 / 0 / 0 / 5,33e-15 | 200 / 0 / 0 / 5,33e-15 | 200 / 0 / 0 / 4,44e-15 |
| T10. Erreurs L1 et dépassements | Résultats communs, ci-dessous | Résultats communs | Résultats communs |

### T5. Débit de cellule et ressaut

L’emplacement exact du ressaut est 11,66562 m. Sa position discrète varie encore légèrement dans les dernières secondes. Les maxima de l’écart de débit sont lus dans les cellules, y compris au ressaut.

| Régime et mailles | Max écart de q, Audusse / Chen-Noelle / SRM | Ressaut, Audusse / Chen-Noelle / SRM |
|---|---:|---:|
| Fluvial, 200 | 0,02653 / 0,02653 / 0,02653 | Aucun |
| Fluvial, 400 | 0,01355 / 0,01355 / 0,01355 | Aucun |
| Sans choc, 200 | 0,01785 / 0,01785 / 0,01785 | Aucun |
| Sans choc, 400 | 0,00918 / 0,00918 / 0,00918 | Aucun |
| Avec choc, 200 | 0,04613 / 0,04613 / 0,04965 | 11,67657 / 11,67657 / 11,69391 |
| Avec choc, 400 | 0,04447 / 0,04447 / 0,04016 | 11,67745 / 11,67745 / 11,69199 |

### T8. Cotes et variations dans la cuve

Dans chaque case figurent la TV du cœur et l’intervalle des cotes dans les mailles mouillées, pour les ondes (b) avec le seuil de Lu. La TV du cœur est calculée sur la même fenêtre géométrique pour les trois candidats. Les extrema sur l’ensemble mouillé incluent les queues de mouillage numérique.

| Temps | Audusse | Chen-Noelle | Xia SRM |
|---|---:|---:|---:|
| 250,75 s | 5,690 / [7,043 à 18,256] | 5,725 / [7,064 à 17,336] | 5,743 / [7,044 à 18,262] |
| 500,65 s | 9,043 / [5,960 à 18,237] | 9,003 / [5,913 à 14,865] | 10,243 / [5,443 à 18,236] |
| T | 12,743 / [4,119 à 18,254] | 12,954 / [3,931 à 17,279] | 15,245 / [3,696 à 19,143] |
| 5T | 9,293 / [6,885 à 18,225] | 9,110 / [7,040 à 13,631] | 14,194 / [3,881 à 19,155] |

### T10. Vitesses d’onde HLL sur fond plat

Chaque entrée L1 donne le couple (L1(h),L1(q)). Tous les dépassements inférieurs et supérieurs des extrema de (h) et (q) sont nuls à la date de mesure.

| Rupture | Ondes (a) | Ondes (b) |
|---|---:|---:|
| Stoker, rapport 10 | 1,7541e-4 / 2,7784e-5 | 1,7584e-4 / 2,7882e-5 |
| Stoker, rapport 100 | 1,9852e-4 / 3,4358e-5 | 2,0342e-4 / 3,5201e-5 |
| Stoker, rapport 1 000 | 2,1198e-4 / 4,0008e-5 | 2,1674e-4 / 4,1015e-5 |
| Ritter | 1,8813e-4 / 3,4461e-5 | 1,9297e-4 / 3,5519e-5 |

## Résultats défavorables et décision

Chen-Noelle présente une erreur non monotone sous raffinement en T3. La SRM réduit l’erreur d’un facteur voisin de deux à chaque doublement et retrouve la gravité de la pente uniforme dans T2. En T5, elle améliore L1(h) en transcritique sans choc. Son ressaut se trouve environ 2,6 à 2,8 cm trop loin en aval, contre 1,1 à 1,2 cm pour Audusse et Chen-Noelle. Dans le cas avec choc, les variations de profondeur entre 190 et 200 s atteignent 1,7 mm selon le calcul, ce qui borne la portée de la comparaison stationnaire.

En T6, les trois grilles grossières surestiment le débit de leur grille fine, qui reste une référence numérique. À la grande amplitude, le champ de débit SRM à 32 mailles varie encore de 0,00746 m²/s entre 75 et 80 s. Le débit spatial moyen de la SRM grossière vaut 0,01650 m²/s en moyenne temporelle sur cette fenêtre, où son étendue est de 1,10e-4 m²/s. Le ratio 7,459 décrit le relevé à 80 s. Dans T7, la TV maximale de la SRM grossière dépasse celle des deux autres calculs grossiers, et demeure en dessous de celle de sa propre référence fine ramenée à 120 mailles.

En T8 avec le seuil de Lu, la SRM a le plus grand excès de variation à 500,65 s et à une période. À cinq périodes, son L1(h) atteint environ 1 729 m², contre 11 267 pour Audusse et 11 495 pour Chen-Noelle avec (b). La variante (a) avec seuil atteint aussi cinq périodes pour les trois schémas. En sec strict avec (b), les deux arrêts surviennent avec un débit non nul dans une maille de hauteur zéro. T9 passe la campagne prévue avec Manning et (a). Ces deux essais sollicitent des régimes distincts.

Je recommande **Xia SRM par défaut**, pour la gravité en lame mince sur pente et la convergence de T3, avec **Audusse comme témoin** de l’équilibre au repos et des cas à fond plat. J’adopte **les vitesses (a)** pour HLL en test croisé et comme premier choix à valider pour les ondes externes de HLLC. T10 donne des erreurs L1 légèrement inférieures pour (a) sur chacune des quatre ruptures et aucun dépassement pour les deux estimations. Le front de Ritter de (b) conserve néanmoins la vitesse exacte du bord de la détente au contact d’un lit sec. Les hauteurs de face sont majorées par celles des cellules avec les trois reconstructions. La borne aux centres, fantômes inclus, vaut pour (a). Pour (b), le front sec peut atteindre deux fois la célérité de cellule au repos.

**Accord conditionnel pour la décision de développement.** Je retiens les volumes finis d’ordre 1 sur grille cartésienne uniforme, SRM, HLLC avec HLL en test croisé, Manning implicite en solution fermée, Euler explicite et bords par invariants de Riemann. Je retiens une CFL au plus égale à 0,5 en 2D sur l’état courant, appliquée à une somme des contributions directionnelles `a_x/dx + a_y/dy`, avec des bornes d’onde qui incluent les états fantômes. L’oracle garde Audusse comme valeur par défaut de son interface existante. Ce lot établit la borne des vitesses de face pour (a) et mesure les comportements 1D avec HLL. La positivité et la stabilité 2D avec HLLC, le traitement du débit à profondeur quasi nulle, les coins et changements de régime aux frontières, ainsi que l’indépendance du débit envers la grille sur un fond sous-résolu restent à démontrer.
