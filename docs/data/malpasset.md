# Malpasset et la vallée du Reyran

> Recherche du 29 décembre 2026. Rupture du barrage de Malpasset, 2 décembre 1959, commune de Fréjus.
> Vérification : mesures extraites par programme des tableaux publiés ; volume et repère calculés par `data/tools/reyran_terrain.py` ; relecture par un autre modèle, consignée dans la PR.

## 1. Verdict

| Usage | Réponse |
|---|---|
| Démonstrateur : exercice de rupture sur le relief actuel | **Oui, sous hypothèses.** Le relief est ouvert et complet sur la vallée. Restent à poser : le fond du lit, la condition en mer, et le passage de l'eau sous l'autoroute |
| Cas de validation contre les mesures de 1959, embarqué dans le dépôt | **Non, en l'état.** La copie officielle du relief d'avant la rupture est diffusée dans un ensemble sous GPLv3, que la [décision X1](../plans/decisions.md) tient hors du dépôt. Aucune copie aux droits plus larges et prouvés n'a été trouvée |
| Comparer un calcul sur le relief actuel aux mesures de 1959 | **Pas comme preuve.** La vallée a changé : l'écart mêlerait l'erreur du calcul et celle du relief |

Deux questions de droits restent ouvertes, et tout contact extérieur revient au porteur du projet (X4) :

1. À EDF : les points numérisés de 1931 peuvent-ils être redistribués hors GPL ?
2. À EDF pour la maquette, aux archives pour le relevé de police : quels droits sur les mesures d'origine ? Le fichier reprend des valeurs publiées dans des articles sous CC BY 4.0, avec leur source. Il n'est pas établi que cette licence règle les droits des relevés d'origine. **À régler avant toute diffusion hors du dépôt privé** ; en cas de refus, le fichier est retiré.

## 2. Mesures

[`measurements.csv`](../../data/observations/malpasset/measurements.csv) contient 29 points, dans le repère local des publications.

| Mesure | Nombre | Origine |
|---|---|---|
| Laisses de crue relevées par la police, P1 à P17 | 17 niveaux maximaux | Relevé d'après catastrophe |
| Transformateurs électriques, A à C | 3 instants de coupure, en secondes depuis la rupture supposée | Indice indirect du passage de l'eau |
| Maquette d'EDF au 1/400, S6 à S14 | 9 niveaux maximaux et temps d'arrivée, convertis à l'échelle réelle | Modèle réduit de 1964 |

Les niveaux et les rives viennent de Biscarini et al., et Qiao et al. donnent les mêmes niveaux aux sondes. Les coordonnées des sondes viennent de Qiao et al., écrites au centimètre ; celles de Biscarini et al. sont gardées à côté et en diffèrent de 0,1 m au plus. Les sondes S6 à S14 s'appellent G6 à G14 dans le premier article, et 6 à 14 dans le second.

Sources et licence : Biscarini et al. 2016, [Water 8(11), 545](https://www.mdpi.com/2073-4441/8/11/545), tableaux 2 à 4 ; Qiao et al. 2022, [Water 14(17), 2671](https://www.mdpi.com/2073-4441/14/17/2671), tableau 1. Les deux articles sont publiés sous CC BY 4.0. Les droits sur les relevés d'origine sont **inconnus**, comme leur incertitude.

À savoir avant de comparer :

1. Les temps d'arrivée aux sondes existent en deux séries, écartées de 9 s au plus. Les deux sont gardées. La source primaire reste à lire.
2. Le transformateur A est à X = 5500 dans Biscarini et al., et à X = 5550 dans la documentation de TELEMAC et dans [celle de BASEMENT](https://arxiv.org/pdf/2102.12862). Le fichier garde la valeur de sa source.
3. L'instant exact de la rupture est incertain. Les délais de A à B (1140 s) et de A à C (1320 s) s'affranchissent de cet instant. Ils gardent l'incertitude du lien entre l'arrivée de l'eau et la coupure.
4. Une étude tierce rapporte que P13, P14, P16 et P17 seraient sous le sol de la carte de 1931. Non revérifié ici.
5. Plusieurs codes publiés dépassent les sondes S7 et S9 de plusieurs mètres. Un centimètre sur la maquette vaut quatre mètres sur le terrain.

## 3. Relief d'avant la rupture

EDF a numérisé 13 541 points d'une carte IGN de 1931 au 1/20 000. Les codes publiés s'en servent presque tous.

| Où | Licence affichée |
|---|---|
| Dépôt officiel openTELEMAC, exemple `malpasset` | GPLv3 pour l'ensemble ; rien de propre aux données |
| Dépôts dérivés (Zenodo, GitHub) | GPLv3, ou licence plus large sans preuve que l'auteur pouvait l'accorder : à ne pas retenir |
| Feuille de 1931 au 1/20 000 | Inconnue ; absente du catalogue IGN interrogé |

Voie ouverte, non essayée : reconstruire le relief par photogrammétrie. L'IGN diffuse sous Licence Ouverte 2.0 cinq clichés du 1er août 1950, avant le barrage, et des clichés des 4 et 16 décembre 1959, juste après ([conditions](https://remonterletemps.ign.fr/cgu)). La précision atteignable est inconnue.

## 4. Relief actuel

Le jeu `reyran-gorge` couvre le site du barrage. Le jeu `reyran-vallee` le complète, de la retenue à la mer. Vol de juin 2022.

- **La cuvette actuelle peut encore servir.** Fermée par un mur fictif sur la ligne du barrage et remplie à la cote du soir de la rupture (100,12 m), elle contient un volume du même ordre que les 48 à 50 millions de m³ libérés, d'après les publications. Le résultat ne change ni avec la longueur du mur ni, à un demi-pour-cent près, avec le pas ([rapport](../../validation/reports/gates/r0/terrain-reyran.json)). Il ne prouve pas que le fond est resté le même.
- **L'aval a changé.** Le Reyran a été endigué sur un nouveau tracé après 1960, et l'autoroute A8 franchit la vallée sur des remblais. Leurs passages sous la chaussée sont à contrôler avant tout calcul.
- **Une station mesure le débit dans la vallée**, à Sainte-Brigitte (`Y532501001`, puis `Y532501002`). Elle a enregistré la crue du 1er décembre 2019, dont la pointe est qualifiée de douteuse par le producteur. Une étude de cette crue est une piste : il faut encore des niveaux ou une emprise observés, et le rattachement de l'échelle au relief. L'hydrogramme se prend dans l'[archive nationale](sources.md#5-débits-et-hauteurs).

## 5. Passer du repère local au Lambert-93

Aucune conversion publiée n'a été trouvée. Celle-ci est déduite d'un ajustement entre les coordonnées locales et 29 points homologues d'un fichier public dont le système n'est pas indiqué. Il a été interprété comme du Lambert II étendu :

```text
E = 953595 + Y      N = 1849222 − X      en EPSG:27572, puis conversion vers EPSG:2154
```

Contrôle de plausibilité : les 17 laisses de crue ont été déplacées de −400 à +400 m sur le relief actuel, pour chercher où leur altitude colle le mieux au sol. Sur l'ensemble des points, le meilleur calage tombe tout près de la formule. Sur les seuls points P1 à P8, les plus proches du barrage, il s'en éloigne ([rapport](../../validation/reports/gates/r0/terrain-reyran.json)). La formule suffit donc à placer les points sur une carte. **Sa précision n'est pas établie**, et la référence d'altitude des mesures n'est pas documentée : ne pas s'en servir pour comparer des niveaux.

## 6. Paramètres publiés

| Paramètre | Valeur | Source |
|---|---|---|
| Cote de la retenue le soir du 2 décembre | 100,12 m ; les calculs prennent 100 m | [CFBR](https://www.barrages-cfbr.eu/IMG/pdf/2022_06_04_cfbr_malpasset_accident_cigb21.pdf) |
| Volume libéré | 48 à 50 millions de m³ | [Dewals et al. 2006](https://orbi.uliege.be/bitstream/2268/2609/1/Full%20paper%20final.pdf), Biscarini et al. 2016 |
| Frottement | Strickler de 30 à 40 d'après la maquette, soit un Manning de 0,033 à 0,025 ; les calculs prennent souvent 0,033 | Dewals et al. 2006 ; [George 2010](https://www.bu.edu/pasi-tsunami/files/2012/11/George2010.pdf) |
| Rupture | Totale et instantanée, vallée à sec en aval | Hypothèse commune aux codes publiés |

Un débit de pointe de 30 000 m³/s circule sans méthode citée : ne pas l'employer comme une mesure.

Voir aussi : [sources de données publiques](sources.md), [cas réels mesurés](cas-reels.md).
