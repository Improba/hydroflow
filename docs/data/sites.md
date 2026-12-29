# Sites candidats du démonstrateur

> **Brouillon** : une première relecture a rendu une objection, les corrections de la note ne sont pas finies.
> État au 29 décembre 2026. Cette note donne à la synthèse de quoi choisir le site du démonstrateur 1 (O2, V8) et la taille des exemples. Elle propose, la porte R0 tranche.
> **Les durées reposent sur une vitesse provisoire du prototype.** La commande de la section 6 les recalcule avec la vitesse définitive.
> Vérification : chiffres écrits par `data/tools/site_estimates.py` dans [le rapport](../../validation/reports/gates/r0/sites.json) ; relecture par un autre modèle, consignée dans la PR.

## 1. Proposition

| Rang | Site | Pourquoi |
|---|---|---|
| 1 | **Vallée du Reyran**, onde de rupture fictive | Le calcul de la vallée entière a déjà tourné, en quelques minutes. Toutes les données nécessaires sont ouvertes, et le lit presque à sec réduit le poids du fond inconnu |
| 2 | **Quimperlé**, crue du 24 décembre 2013 | Seul site avec relief, profils du lit, débits et niveaux observés. Plus long à calculer et à préparer. Meilleur candidat pour comparer à des mesures |
| 3 | **Basse vallée de la Liane**, crue du 10 novembre 2023 | Vallée ouverte et courte, avec des repères de crue nombreux. Pas de fond du lit, et le niveau aval manque dans les données ouvertes |

Le Reyran et Quimperlé se complètent : le premier montre, le second prouve. Rien n'oblige à les faire dans la même phase.

## 2. Données et droits

| Pièce | Reyran | Quimperlé | Liane |
|---|---|---|---|
| Relief à 0,5 m | MNT LiDAR HD, 95 dalles, vol de 2022 | MNT LiDAR HD, 64 dalles, vols de 2024 et 2025 | MNT LiDAR HD, 40 dalles, vols de 2023 et 2024 |
| Fond du lit | Aucun | Profils levés, base de Bretagne ; une partie est interpolée ou sans méthode indiquée | Aucun trouvé |
| Débit d'entrée | Sans objet : retenue fictive | Ellé et Isole, dans l'archive nationale | Isques, dans l'archive nationale |
| Niveau aval | Mer, à supposer | Laïta à Quimperlé, dans l'archive ; marée à l'aval | Barrage Marguet : vu sur l'HydroPortail, **absent de l'archive** |
| Niveaux observés | Aucun pour cet exercice | 41 cotes valables, dont 16 maxima | Repères sur les communes riveraines, pour trois pointes (7, 10 et 14 novembre) ; environ la moitié sans avis sur leur qualité |
| Droits | Licence Ouverte 2.0 | Licence Ouverte 2.0 ; repères réutilisables avec mention | Licence Ouverte 2.0 ; mêmes conditions pour les repères |

Détail des sources et des licences : [sources](sources.md), [Malpasset](malpasset.md), [cas réels](cas-reels.md). Les quatre jeux de dalles sont inscrits dans `data/manifest.toml`.

## 3. Fond du lit : hypothèse par site

Le relief donne l'altitude de l'eau le jour du vol, pas celle du fond (question Q3 du [produit](../PRODUCT.md)).

| Site | Hypothèse proposée | Effet attendu |
|---|---|---|
| Reyran | Garder le relief tel quel, et l'afficher | Faible devant une lame de plusieurs mètres. À vérifier par une variante au lit abaissé |
| Quimperlé | Creuser le lit d'après les profils levés seulement, après avoir établi leur référence d'altitude | Fort : le lit porte une grande part du débit |
| Liane | Lit creusé d'une profondeur supposée, avec deux variantes | Fort, et non contrôlable sans levé |

## 4. Taille et durée

Vitesse retenue : 74 millions de mailles traitées par seconde, sur le processeur du portable. Carte graphique non comptée.

**Reyran**, 96 km², une heure simulée. Le calcul traite en moyenne 26 % de la grille, d'après le calcul fait à 10 m.

| Pas | Mailles | Pas de temps | Durée | Durée si toute la grille est traitée | Résultats bruts, une image par minute |
|---|---|---|---|---|---|
| 10 m | 0,96 M | 18 497 | 1 min | 4 min | 0,7 Go |
| 5 m | 3,84 M | 36 994 | 8 min | 32 min | 2,8 Go |
| 2 m | 24 M | 92 485 | 2 h 10 | 8 h 20 | 17,6 Go |

**Mesuré** : à 10 m, le calcul a pris 142 s avec 4 fils sur un poste chargé, contre 1 min estimée. Ces conditions donnent 33 millions de mailles par seconde : doubler les durées du tableau pour un poste occupé. [Diagnostic du calcul](../../validation/reports/gates/r0/reyran-vallee-prototype.json).

**Crues**, 72 heures simulées. La durée basse ne compte que le fond de vallée ; la haute compte toute la grille. Une grille bien découpée, limitée à la vallée, approche la durée basse.

| Site | Pas | Mailles | Durée basse | Durée haute | Résultats bruts, une image par quart d'heure |
|---|---|---|---|---|---|
| Quimperlé, 64 km² | 10 m | 0,64 M | 5 min | 1 h 36 | 2,2 Go |
| | 5 m | 2,56 M | 40 min | 12 h 51 | 8,9 Go |
| | 2 m | 16 M | 10 h 25 | 8,4 jours | 55,5 Go |
| Liane, 40 km² | 10 m | 0,40 M | 6 min | 48 min | 1,4 Go |
| | 5 m | 1,60 M | 51 min | 6 h 21 | 5,5 Go |
| | 2 m | 10 M | 13 h 21 | 4,1 jours | 34,7 Go |

À 10 m, le lit de ces rivières ne fait que quelques mailles de large : bon pour essayer, trop grossier pour prouver.

## 5. Exemples proposés pour D2

Le parcours complet tient en dix minutes, avec deux variantes à calculer.

| Exemple | Contenu | Durée | Temps visé proposé |
|---|---|---|---|
| Prêt à calculer | Reyran, vallée entière à 10 m, une heure simulée | 142 s mesurées, poste chargé | 3 min par variante |
| Étude du démonstrateur | Même vallée à 5 m | 8 à 19 min estimées | 20 min |
| Secours, si le premier est trop lent | Gorge seule à 5 m, 240 000 mailles, 30 min simulées | 25 s mesurées par le prototype | 1 min |

À faire avant D2 :

1. **Présenter le Reyran comme un exercice.** La catastrophe de 1959 a fait plus de 400 morts dans cette vallée. Aucun écran ne parle de reconstitution, et la vallée a changé depuis.
2. Poser un niveau de mer. Le prototype traite la mer comme un sol sec, ce qui fausse l'aval.
3. Refaire l'estimation si le schéma retenu change le pas de temps.
4. Pour une crue, le moteur doit accepter un débit d'entrée et un niveau aval variables. Le prototype ne les a pas.

**Malpasset 1959 comme cas à mesures** : pas dans le dépôt, tant que les droits du relief de 1931 ne sont pas établis ([détail](malpasset.md)).

## 6. Méthode et limites

`durée = mailles × part traitée × (durée simulée / pas de temps) / vitesse`, avec `pas de temps = 0,5 × pas / vitesse d'onde`.

```bash
scripts/fetch_data.sh reyran-gorge reyran-vallee quimperle liane
python data/tools/site_estimates.py validation/reports/gates/r0/sites.json --throughput 74e6
```

| Donnée | Origine |
|---|---|
| Vitesse d'onde et part traitée du Reyran | Lues dans le calcul à 10 m. Supposées valables à 5 m et à 2 m |
| Vitesse d'onde des crues : 12,9 m/s à Quimperlé, 10,2 m/s sur la Liane | **Supposée**, pour 9 m et 6 m d'eau au plus profond avec un courant de 3,5 et 2,5 m/s environ |
| Fond de vallée des crues | Surface reliée à la rivière et située à moins de 6 m (Quimperlé) ou 5 m (Liane) au-dessus d'elle, au pas de 5 m. **Ce n'est pas une carte d'inondation** |
| Passage de l'eau | Contrôlé sur l'axe principal : l'eau relie l'amont à l'aval en montant de 3,3 m (Reyran), 3,0 m (Quimperlé) et 1,5 m (Liane) au-dessus du lit voisin. L'autoroute A8 ne ferme donc pas le Reyran. Les affluents et les buses n'ont pas été contrôlés |

Non mesuré : mémoire par maille, archive compressée, vitesse avec tous les cœurs sur un poste calme, carte graphique, rupture à 5 m et à 2 m sur la vallée entière.

Le tracé des rivières (`data/observations/river-axes/axes.geojson`) vient de la BD TOPAGE, arrondi au mètre.
