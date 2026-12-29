# Sites candidats du démonstrateur

Cette note instruit Q2 et Q3 de la [référence du produit](../PRODUCT.md) pour la synthèse R0.
Le choix reste provisoire. Les projections de durée servent au dimensionnement. Les essais
du prototype servent à mesurer les coûts et à repérer des sensibilités.

## Proposition

| Site | Usage proposé | Condition principale |
|---|---|---|
| Vallée du Reyran | Premier candidat pour une onde de rupture fictive sur le terrain actuel | Vérifier le traitement du lit, du franchissement de l’A8 et de l’aval marin avec le schéma de D2 |
| Quimperlé, 24 décembre 2013 | Premier candidat à instruire pour une comparaison à des mesures et repli fluvial possible | Raccorder les altitudes, qualifier les hydrogrammes, inventorier les ouvrages de 2013 et traiter la marée |
| Basse vallée de la Liane, 10 novembre 2023 | Repli fluvial conditionnel pour un exercice de crue | Obtenir la série aval du barrage Marguet ou tester plusieurs conditions aval, puis qualifier l’état initial et les repères par pointe |

Malpasset 1959 reste écarté comme cas à mesures tant que les droits sur le relief historique
ne sont pas établis. Présenter l’exercice du Reyran comme une rupture fictive sur le relief
actuel, distincte de la catastrophe. Voir [Malpasset](malpasset.md).

## Données, droits et hypothèses de fond

| Pièce | Reyran | Quimperlé | Liane |
|---|---|---|---|
| Relief IGN à 0,5 m, Licence Ouverte 2.0 | 95 dalles, vol de 2022 | 64 dalles, vols de 2024 et 2025 | 40 dalles, vols de 2023 et 2024 |
| Fond du lit | Hypothèse de départ, relief brut. Comparer à un lit abaissé et varier le Manning | Creuser à partir des profils levés de la banque bretonne, Licence Ouverte 2.0. Contrôler leur méthode, leur date et leur référence verticale | Lit de profondeur supposée, à varier en attendant des levés |
| Forçages | Retenue fictive et lâcher instantané. Niveau marin et rugosité supposés | Débits Ellé et Isole et hauteur de la Laïta à la confluence dans l’archive nationale, Licence Ouverte 2.0 | Débit à Isques dans la même archive. Hauteur au barrage Marguet repérée sur HydroPortail, absente de l’archive consultée |
| Observations | Aucune pour cet exercice | 41 cotes retenues, dont 16 maxima. Réserver les repères indépendants de la cote utilisée à l’aval | Trois pointes, les 7, 10 et 14 novembre. Qualité non renseignée pour environ la moitié des repères |

Les repères réutilisés portent la mention © VIGICRUES et la date de mise à jour. Le dossier
n’établit pas de licence de réutilisation pour HydroPortail. Voir les [sources
publiques](sources.md), la [fiche des cas réels](cas-reels.md) et le [manifeste](../../data/manifest.toml).

À Quimperlé, expliquer également l’écart de cote de 0,8 m à Ty Nadan et les pointes douteuses
des deux séries. L’aval sous influence de marée et les apports variables sont des prérequis
au repli fluvial. La fenêtre de chiffrage de la Liane va du 9 novembre à 00 h UTC au
12 novembre à 00 h UTC. Elle couvre la pointe du 10. Vérifier l’état initial après celle du 7
et qualifier les repères associés au 10. Tester une fenêtre plus longue si l’état initial ou
les conditions aval modifient les résultats. Quimperlé est chiffré du 23 au 26 décembre à
00 h UTC, avec le même statut d’hypothèse.

## Taille et coût

Le [rapport de comparaison](../../validation/reports/gates/r0/sites-comparaison.json) donne
les mailles, le nombre de pas, les minutes et le volume par site à 10, 5 et 2 m. Le Reyran
couvre 96 km² sur une heure simulée, Quimperlé 64 km² sur 72 heures et la Liane 40 km² sur
72 heures. À 10 m, les deux lits fluviaux occupent quelques mailles en largeur. Cette
résolution sert à préparer un essai.

| Site | Scénario partiel | Scénario entier |
|---|---|---|
| Reyran | Part de la grille traitée observée à 10 m dans le diagnostic marin, réutilisée à 5 et 2 m | Toutes les mailles à chaque pas |
| Quimperlé | Masque connecté à l’axe, en deçà de 6 m au-dessus du voisinage du lit | Toutes les mailles à chaque pas |
| Liane | Même méthode, avec un seuil de 5 m | Toutes les mailles à chaque pas |

Les deux scénarios représentent des charges de calcul. Ils ne bornent pas le temps réel.
La part de fond de vallée est un indicateur géométrique. Elle ne mesure pas les cellules
traitées pendant une crue. Vérifier que tout découpage préserve les zones de débordement,
de stockage et de confluence, puis mesurer son coût. La comparaison entre les deux crues
s’inverse selon le scénario. Le coût des sorties dépend du nombre d’images et des champs.
Le volume brut suppose 12 octets par maille et par image pour trois champs `f32`, sortie
initiale comprise. Les crues ont une image toutes les quinze minutes et le Reyran toutes
les minutes.

La commande applique un CFL de 0,5 et arrondit le nombre de pas à l’entier supérieur. Pour
le Reyran, la vitesse d’onde effective est déduite du pas moyen et du CFL du calcul
source. Pour les crues, elle est supposée à 12,9 m/s et 10,2 m/s, respectivement, d’après
la somme de la vitesse maximale du courant et de la célérité gravitaire. Tester l’effet du
schéma, du pas et des conditions aux limites.

## Reyran, essais de préparation

À 1 m, le contrôle local croise l’axe principal BD TOPAGE avec les tronçons A8 de la
BD TOPO. Le [diagnostic de l’A8](../../validation/reports/gates/r0/reyran-a8.json) donne
les deux croisements près du même pont et les cotes de connexion, proches de celles du
lit amont. La moyenne à 1 m et la connexité donnent un indice de passage. Vérifier le
tablier et les ouvertures, ainsi que l’effet du passage sur la grille de D2.

Le [diagnostic des variantes](../../validation/reports/gates/r0/reyran-vallee-mer.json)
documente une mer initialisée à 0 m NGF avec un fond fictif à −1 m sur la dalle absente
1004-6265. L’eau marine est initialisée sous cette cote, sur la composante reliée à la
dalle. Le prototype utilise des murs au nord et à l’ouest et des sorties libres à l’est
et au sud. Une condition marine évolutive ou à cote fixée reste à vérifier. Par rapport
au cas de référence, une variante porte le Manning uniforme de 0,035 à 0,045 et une
autre abaisse d’un mètre les mailles de l’axe BD TOPAGE au sud du barrage, hors retenue
et mer initiale. Le rapport compare les profondeurs maximales et les temps d’arrivée à
deux sondes, ainsi que l’emprise nouvellement mouillée. Ces sensibilités demandent à être
rejouées avec un lit et des ouvrages qualifiés, sur la grille livrée.

Les seuils à 5 m du rapport sont des diagnostics de connexion entre deux graines fixes à
quatre voisins. Le minimum de cote employé pour l’axe repose sur une fenêtre carrée de
100 m de part et d’autre. Elle peut emprunter la cote d’un méandre, d’un affluent ou d’une
branche voisine. L’effet de la résolution et le traitement par tronçon hydraulique
restent à évaluer pour employer ces masques dans une simulation.

## Exemple prêt à calculer

Proposer d’abord la vallée à 10 m, une heure de simulation, et comparer les deux variantes
de rugosité. Viser trois minutes de calcul par variante et dix minutes pour le parcours
de comparaison complet. Les chronos du prototype incluent lecture du cas,
calcul et écritures brutes. Le rapport indique aussi le pic de mémoire du processus. Mesurer aussi la préparation, le chargement, l’affichage et la comparaison dans
D2 avant de confirmer l’objectif. La vallée à 5 m reste candidate à l’étude principale
avec un temps visé de vingt minutes. Le scénario grille entière dépasse cette cible.
Vérifier après choix du schéma et de la configuration.

Si la vallée à 10 m dépasse son budget, examiner la gorge à 5 m. Le
[diagnostic du repli](../../validation/reports/gates/r0/reyran-gorge-prototype.json) est
celui d’une retenue fictive à 85 m NGF sur 240 000 mailles, pour 30 min simulées. Ce calcul
a un domaine et une retenue distincts de ceux de la vallée. Le temps visé est d’une minute
par variante et reste à vérifier sur la configuration livrée.

## Rejouer le chiffrage

Depuis la racine, dans l’environnement de `data/tools/requirements.txt`.

```bash
scripts/fetch_data.sh reyran-gorge reyran-vallee quimperle liane
scripts/fetch_data.sh --check reyran-gorge reyran-vallee quimperle liane
python data/tools/test_site_estimates.py
python data/tools/site_estimates.py validation/reports/gates/r0/sites-comparaison.json \
  --vertical-report validation/reports/gates/r0/sites-indicatif.json
```

L’[extrait indicatif du fil V](../../validation/reports/gates/r0/sites-indicatif.json)
donne le débit mesuré sur trois passes Xia `f64` sur un cœur P, pendant les 180 premières
secondes simulées du cas de la gorge à 5 m. Le pas moyen et la fraction active de
l’extrait proviennent du calcul complet de la gorge. La charge externe invalide la
qualification des chronos. Le rapport de comparaison utilise la médiane de débit
comme scénario de sensibilité. Le débit est
le seul paramètre changé. Les pas de temps et parts de grille restent ceux des
configurations de la présente note. Les temps extrapolés restent à confirmer par un
calcul complet sur le schéma et la machine retenus.

Le rapport conserve les empreintes des terrains vérifiés, des axes dérivés BD TOPAGE, du
manifeste, des scripts et des diagnostics utilisés. Pour une autre mesure, renseigner à
la fois `--throughput` en mailles traitées par seconde et `--basis` avec sa référence
et sa configuration. Garder le diagnostic [aval sec](../../validation/reports/gates/r0/reyran-vallee-prototype.json)
et la [première projection](../../validation/reports/gates/r0/sites.json) comme traces de la
relecture initiale.

La première projection utilisait 74 millions de mailles traitées par seconde. Le
diagnostic à aval sec sur poste chargé implique 32,6 millions, soit un facteur de durée
d’environ 2,3 pour les mêmes hypothèses. Le rapport révisé indique le débit retenu pour
ses scénarios. Une projection GPU requiert une mesure comparable sur la configuration
livrée. Il reste à vérifier la sensibilité du coût au découpage, aux écritures, au
relief et à la charge.
