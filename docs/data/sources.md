# Sources de données publiques

> Accès essayés le 29 décembre 2026, par des appels réels. Ce fichier dit ce que chaque source donne, sous quels droits, et ce qu'elle ne donne pas.
> « Inconnu » veut dire : cherché et non trouvé. Un droit inconnu n'est jamais supposé acquis.
> Vérification : appels et empreintes par programme ; relecture par un autre modèle, consignée dans la PR.

## 1. En bref

| Besoin | Source retenue | Droits | Automatisable |
|---|---|---|---|
| Relief | MNT LiDAR HD (IGN), 0,5 m | Licence Ouverte 2.0 | Oui, avec contrôle d'empreinte |
| Relief, repli | RGE ALTI (IGN), 1 m | Licence Ouverte 2.0 | Oui |
| Tracé des cours d'eau | BD TOPAGE (Sandre) | Licence Ouverte 2.0 | Oui, mais la réponse change d'ordre à chaque appel |
| Débit et hauteur du dernier mois | Hub'Eau, temps réel | Licence Ouverte | Oui |
| Débit moyen et maximum par jour, sur la durée de vie de la station | Hub'Eau, observations élaborées | Licence Ouverte | Oui |
| Déroulé détaillé d'une crue passée | Archive nationale des stations hydrométriques | Licence Ouverte 2.0 | Oui, par archives de 0,2 à 1,1 Go ; essayé sur trois d'entre elles |
| Fond des rivières | **Aucune source nationale ouverte trouvée** ; des bases locales existent, dont la Bretagne | À lire base par base | Selon la base |
| Occupation du sol, pour estimer le frottement | OCS GE ou CoSIA (IGN) | Licence Ouverte 2.0 | Licence lue ; accès non essayé |
| Relief côtier et petits fonds | Litto3D PACA 2015 (Shom) | Licence Ouverte 2.0 | Licence lue ; accès non essayé |

## 2. Conventions

- Un seul système de coordonnées projeté par étude. En France : EPSG:2154 (Lambert-93), altitudes NGF-IGN69.
- Temps en UTC. Unités SI dans le moteur, unités écrites aux frontières.
- Une valeur absente reste absente. Elle n'est jamais comblée sans le dire.
- Un agrandissement de maille se fait chez nous, par moyenne de blocs du relief natif. Une maille qui contient une valeur absente est absente.

## 3. Relief : MNT LiDAR HD

| Sujet | Constat |
|---|---|
| Licence | [Fiche data.gouv.fr](https://www.data.gouv.fr/datasets/mnt-lidar-hd) : Licence Ouverte 2.0 |
| Accès | Service raster de la Géoplateforme, sans clé. Pour chaque dalle, la couche `IGNF_LIDAR-HD_METADONNEE:metadata` du service WFS donne la date du vol, la date d'édition et une adresse de téléchargement. Cette adresse est une requête `GetMap` du service raster, calée sur la grille native : c'est elle que le manifeste inscrit |
| Format | Dalle de 1 km, 2000 × 2000 valeurs, GeoTIFF 32 bits non compressé, environ 16 Mo, valeur absente -9999. Le fichier porte la projection Lambert-93 mais ne nomme pas son système géodésique : c'est la fiche du producteur qui l'établit |
| Stabilité | Deux dalles demandées deux fois, le même jour : octets identiques. C'est un essai, pas une garantie du producteur. Une réédition par l'IGN changera l'empreinte, et la récupération échouera en le disant |
| Débit du service | Environ une requête par seconde annoncée dans les en-têtes ; 5010 pixels au plus par côté |

Pièges constatés :

1. **La grille native est décalée d'un quart de mètre.** Le coin nord-ouest d'une dalle est à (X km − 0,25 m ; Y km + 0,25 m). Une demande calée sur le kilomètre rond est rééchantillonnée : sur la dalle d'essai, presque aucune valeur n'est restée identique, avec un écart maximal de 5,5 m sur une forte pente.
2. **Le service interpole aussi les valeurs absentes** quand on lui demande un autre pas que 0,5 m : on reçoit des altitudes comme −8830 m, qui passent un test sur −9999.
3. **Dans le lit, l'altitude est celle de l'eau le jour du vol**, pas celle du fond.
4. **Les ouvrages** (remblais, ponts, buses) ne laissent pas toujours passer l'eau dans le relief. À contrôler site par site.
5. **En mer, une dalle peut manquer** : c'est le cas de 1004-6265, au large de Fréjus.

Repli : RGE ALTI ([fiche](https://www.data.gouv.fr/datasets/rge-alti-r), Licence Ouverte 2.0), couche `ELEVATION.ELEVATIONGRIDCOVERAGE.HIGHRES` du même service. Ses sources et sa précision varient selon la zone.

## 4. Cours d'eau : BD TOPAGE

- [Fiche](https://www.data.gouv.fr/datasets/bd-topage-r) : Licence Ouverte 2.0. Service WFS du Sandre, `https://services.sandre.eaufrance.fr/geo/topage`, essayé en Lambert-93 et en GeoJSON.
- Elle donne des axes, pas de sections ni de cotes de fond. La largeur n'est qu'une classe.
- Deux appels identiques, sur 2049 tronçons, ont rendu les mêmes objets dans un ordre différent : l'empreinte du fichier change. Archiver l'extrait avec l'étude, et calculer l'empreinte sur l'extrait archivé.

## 5. Débits et hauteurs

**Hub'Eau**, API hydrométrie v2, sans clé. [Conditions](https://hubeau.eaufrance.fr/page/conditions-generales) : Licence Ouverte, usage commercial compris, avec citation de l'auteur.

| Service | Profondeur | Constat |
|---|---|---|
| `observations_tr` | Un mois | Une date plus ancienne est refusée par une erreur explicite |
| `obs_elab` : `QmnJ` débit moyen du jour, `QIXnJ` débit maximal du jour, `HIXnJ` hauteur maximale du jour, `QmM` débit moyen du mois | Depuis l'ouverture de la station, avec des jours manquants | Pas le déroulé de la crue |

- Débits en l/s, hauteurs en mm, heures en UTC.
- `altitude_ref_alti_station` porte des valeurs difficiles à concilier entre stations voisines (13,0 et 0,01193) : un mélange d'unités est possible. À contrôler avant tout usage.
- Une série peut manquer le jour même de la crue. L'Argens à Roquebrune n'a pas de maximum pour les 15 et 16 juin 2010.
- Chaque valeur porte un statut et une qualification. Les plus fortes crues sont souvent « douteuses » : le garder à l'écran.

**HydroPortail** ([mentions légales](https://hydro.eaufrance.fr/edito/mentions-legales)). La consultation est libre et sans compte, et la page « Série de mesures » d'une station propose l'export CSV de ce qu'elle affiche. L'essai, du 30 novembre au 3 décembre 2019, a rendu 68 débits instantanés pour le Reyran (`Y532501001`) et 70 pour l'Argens (`Y531201001`), à pas variable. La page s'alimente à une adresse interne, qui répond aussi à un programme mais n'est ni documentée ni garantie. Le site n'affiche pas de licence de réutilisation : elle est inconnue. Règle : s'en servir pour repérer une crue, et prendre les valeurs à conserver dans l'archive ci-dessous.

**Archive nationale** ([Données aux stations hydrométriques](https://www.data.gouv.fr/datasets/donnees-aux-stations-hydrometriques), Licence Ouverte 2.0). Elle contient, pour chaque station publique, les hauteurs et débits instantanés par année, tels qu'ils étaient en base le 12 mai 2026. Elle se télécharge par gros paquets, selon la première lettre du code de la station. Ouverte pour trois des sept paquets : un dossier par station, un fichier CSV compressé par année, hauteurs en mm et débits en l/s, avec leur qualification. Les crues de Quimperlé (2013), de la Liane (2023), du Reyran et de l'Argens (2019) s'y trouvent. Les premiers liens de la fiche sont morts : prendre ceux dont la description donne les lettres des stations. Une station vue sur l'HydroPortail peut y manquer, comme celle du barrage Marguet.

## 6. Ce qui manque

| Manque | Conséquence |
|---|---|
| Fond des rivières | Hypothèse déclarée et affichée (F-PRJ-006), ou site dont le lit est à sec ou levé |
| Coefficients de frottement | Passer de l'occupation du sol à un coefficient est une hypothèse, pas une donnée |
| Rattachement des échelles des stations au relief | À établir station par station |
| Emprises et niveaux observés, homogènes sur le territoire | Bases locales de repères de crues, aux droits à lire une par une |

## 7. Récupérer les données

`data/manifest.toml` inscrit chaque fichier avec son adresse, sa licence, sa taille et son empreinte. Le cache (`data/cache/`, ou le dossier de la variable `DATA_CACHE`) est ignoré par git.

| Commande | Effet |
|---|---|
| `scripts/fetch_data.sh` | Récupère les jeux par défaut et les vérifie |
| `scripts/fetch_data.sh reyran-gorge reyran-vallee` | Récupère les jeux nommés : ici la vallée entière, dont les deux jeux se complètent |
| `scripts/fetch_data.sh --check` | Contrôle le cache, sans réseau |
| `scripts/fetch_data.sh --lint` | Contrôle le seul manifeste |
| `scripts/fetch_data.sh --list` | Liste les jeux et leur volume |

L'empreinte prouve que le fichier est celui qui a été inscrit, pas que le relief est bon. Avant l'inscription, chaque dalle est contrôlée sur sa projection, son type, son emprise et ses valeurs. Pour le Reyran, c'est `data/tools/reyran_terrain.py` qui le fait ([rapport](../../validation/reports/gates/r0/terrain-reyran.json)).

Ajouter un hôte demande de l'instruire ici d'abord : la liste des hôtes autorisés est dans `scripts/fetch_data.py`.

Voir aussi : [Malpasset et la vallée du Reyran](malpasset.md), [cas réels mesurés](cas-reels.md), [sites candidats](sites.md).
