# Calcul hydraulique sur carte graphique

**Statut proposé pour R0.** Quelles pistes de précision et de parcours conserver pour D5 ?

Le [rapport GPU](../../../validation/reports/gates/r0/gpu.json) compare sur une carte portable
la simple et la double précision, puis un codage entier des hauteurs avec calcul en simple précision.
Le dernier candidat parcourt toute la grille ou saute des tuiles sèches.

Retenir wgpu sur Vulkan comme piste pour D5. Sur la vallée synthétique peu mouillée,
le saut de tuiles augmente le débit nominal. Ce débit compte aussi les cellules sautées.
Le coût en double précision justifie de poursuivre les deux autres pistes.
Aucune comparaison entre bibliothèques n’a eu lieu.

Sur le Reyran, les trois variantes atteignent l’instant final. Des écarts locaux de hauteur
persistent face au [fil vertical](../../../validation/reports/gates/r0/fil-vertical.json).
Les instants intermédiaires, le traitement des murs et les arrondis diffèrent.
La conservation du volume seule ne démontre donc pas l’équivalence.
Le rapport conserve les échecs au repos et au bilan ainsi que l’interruption de la première suite.
La vérification d’Audusse a abouti après recompilation et isolation des essais.
L’origine du signal d’arrêt reste inconnue.

Les mesures synthétiques couvrent des séquences courtes. Le chronomètre exclut
la préparation des données et la récupération des champs.
La cible CAP-1 sur une crue complète reste à mesurer.

Réexaminer à l’entrée de D5 avec des seuils physiques fixés avant essai,
les mêmes instants et bords, des protections contre les débordements du codage entier,
une seconde carte et les coûts de transfert, d’écriture et de calcul soutenu.
