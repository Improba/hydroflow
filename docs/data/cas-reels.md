# Cas réels mesurés

> Recherche du 29 décembre 2026 : terrains réels disposant de mesures, en France puis ailleurs. Le Royaume-Uni, les États-Unis et les cas de laboratoire sont instruits à part, par le fil science.
> Le cap du produit demande au moins deux cas réels avec mesures (CAP-2). Ce fichier dit lesquels sont possibles. Le choix, les seuils et le protocole relèvent du corpus de validation.
> Vérification : licences relues par programme pour le relief, les profils, les débits et les repères de Quimperlé. Pour les autres cas : une seule recherche, à recouper avant usage.

## 1. Verdict

| Rang | Cas | État |
|---|---|---|
| 1 | **Quimperlé** (Ellé, Isole, Laïta), crue du 24 décembre 2013 | Chaque pièce a été vue en ligne, et les droits lus permettent la réutilisation. Reste à extraire les débits de l'archive ouverte et à lever des points techniques |
| 2 | **Châteaulin** (Aulne), décembre 2000 et décembre 2013 | Mêmes producteurs, séries à confirmer dans l'archive. Rivière canalisée : barrages à représenter |
| 3 | **Aude 2018 et Argens 2010** | Jeu conçu pour cet usage, mais **licence inconnue** : l'entrepôt était en maintenance le jour de la recherche |
| 4 | **Gorges de l'Ardèche**, octobre 2021 | Fond levé deux jours avant une crue. **Licence inconnue**, pour la même raison. Pas de laisses |

Quimperlé et Châteaulin se ressemblent : deux rivières bretonnes, sous influence de la marée à l'aval. Pour une preuve variée, viser Quimperlé et un cas méditerranéen.

## 2. Quimperlé, 24 décembre 2013

De la station de Ty Nadan à la confluence, environ 7 km à vol d'oiseau.

| Pièce | Source | Droits lus |
|---|---|---|
| Relief à 0,5 m | MNT LiDAR HD ; dalles présentes sur le site | Licence Ouverte 2.0 |
| Fond du lit | [Banque topo-bathymétrique des cours d'eau en Bretagne](https://www.data.gouv.fr/datasets/banque-de-donnees-topo-bathymetriques-des-cours-deau-en-bretagne) : profils levés sur les trois rivières | Licence Ouverte 2.0 |
| Débits d'entrée | Ellé à Ty Nadan (`J474201001`) et Isole à Quimperlé (`J481301001`), dans l'[archive nationale des stations](https://www.data.gouv.fr/datasets/donnees-aux-stations-hydrometriques) | Licence Ouverte 2.0 |
| Hauteur à la confluence | Station `J490201002`, même archive | Licence Ouverte 2.0 |
| Niveaux observés | [Repères de crues](https://www.reperesdecrues.developpement-durable.gouv.fr/mentions-legales) : 41 cotes jugées valables pour cette crue, dont 16 maxima | Réutilisation et redistribution permises, avec la mention © VIGICRUES et la date de mise à jour ; ne pas croiser avec des données personnelles |

À lever avant d'en faire un cas de validation :

1. **Débits** : les séries de la crue ont été vues sur l'HydroPortail. Leur présence dans l'archive nationale, sous licence ouverte, reste à vérifier.
2. **Référence d'altitude des profils** : non indiquée dans les données. Certains profils sont interpolés ou sans date : les écarter ou les marquer.
3. **Échelle de Ty Nadan** : le niveau calculé à la station s'écarte de 0,8 m du repère voisin, sans explication.
4. **Débits de pointe** : le producteur les qualifie de douteux.
5. **Limite aval** : si la hauteur mesurée à la confluence sert de condition aval, elle ne peut plus servir de mesure de contrôle.
6. **Ouvrages** : clapet, ponts et protections mobiles à inventorier.
7. **Repères** : la plupart viennent de photographies, et leur incertitude est rarement renseignée. Seuls ceux notés comme maximum se comparent à un niveau maximal.

## 3. Jeux à relire quand leur entrepôt répondra

| Jeu | Contenu | À savoir |
|---|---|---|
| [10.57745/IXXNAY](https://doi.org/10.57745/IXXNAY), décrit par [Godet et al. 2025](https://essd.copernicus.org/articles/17/2963/2025/) | Aude 2018, Argens 2010, Alpes-Maritimes 2015 : relief à 5 m, hydrogrammes, laisses, emprises | Débits simulés, pas de bathymétrie. Un jeu antérieur de la même équipe interdit l'usage commercial : ne pas supposer que celui-ci l'autorise |
| [10.57745/vkicab](https://doi.org/10.57745/vkicab) | Gorges de l'Ardèche : relief et fond à 1 m, levés le 1er octobre 2021 | Utile pour la propagation entre deux stations |

## 4. Autres pistes

| Cas | Pourquoi il ne suffit pas |
|---|---|
| Liane et Canche, novembre 2023 | Emprises et repères ouverts, mais pas de bathymétrie. Bons sites de repli pour un démonstrateur de crue |
| Vesdre 2021 (Belgique) | Relief et emprises sous CC BY 4.0, mais ni lit ni débits réunis ; hauteurs interpolées |
| Mandra 2017 (Grèce) | Petit cas sous CC BY 4.0 ; débits seulement simulés |
| Ahr 2021 (Allemagne) | Relief à 10 m, lit non réaliste |
| Alex 2020 (Roya, Vésubie) | Transport solide trop fort pour le modèle visé |
| Malpasset 1959 | Relief d'époque hors du dépôt : voir [la note](malpasset.md) |

Voir aussi : [sources de données publiques](sources.md).
