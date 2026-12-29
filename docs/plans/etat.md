# État d'avancement

> Ce fichier dit où en est le travail, lot par lot, pour les phases ouvertes. Il est mis à jour dans la PR de chaque lot. Une session neuve le lit avant toute chose (voir « Reprendre après une interruption » dans [lancement.md](lancement.md)).
> États possibles : `à faire`, `en cours`, `fait`, `reporté`. L'état d'un lot se lit aussi sur sa PR, qui dit la même chose : aucune branche ni PR, à faire ; PR en brouillon ou ouverte, en cours ; PR fusionnée, fait ; PR fermée avec sa raison, reporté, la raison disant s'il est abandonné ([conventions.md](conventions.md), section 11). La ligne d'un lot est mise à jour par sa propre PR.

## Phase en cours

R0, consolidation, vague 1. S0 est close : les cinq lots et leurs preuves figurent dans la
[clôture du socle](archive/s0.md#12-clôture) et la [PR n° 2](https://github.com/Improba/hydroflow/pull/2).

## R0, consolidation ([plan](r0.md), [essais](r0-essais.md), [produit](r0-produit.md))

| Lot | Titre | Vague | État | PR | Preuve |
|---|---|---|---|---|---|
| R-C1 | Accès aux données et extrait réel | 1 | fait | [n° 6](https://github.com/Improba/hydroflow/pull/6) | [Rapport du Reyran](../../validation/reports/gates/r0/terrain-reyran.json) |
| V | Fil vertical jetable | 1 | à faire | | |
| R-A1 | Schéma 2D et prototype d'oracle | 1 | en cours | branche `feat/science` | [Décision 0010](../architecture/adr/0010-schema-2d.md) proposée ; preuves sous `validation/reports/gates/r0/schema-2d/` ; accord du contradicteur encore refusé sur les bords |
| R-A2 | Fiches de modèle, limites et trajectoire 3D | 1 et 2 | en cours | branche `feat/science` | Fiches [2D](../science/models/shallow-water-2d.md) et [1D](../science/models/saint-venant-1d.md), [limites](../science/limits.md), [modèles locaux](../science/local-models.md), [bibliographie](../science/bibliography.md) ; seconde relecture du contradicteur à reprendre ; règles de `scripts/check_docs.py` sur les fiches et la bibliographie à écrire |
| R-B1 | Outillage de validation et protocole | 1 | en cours | branche `feat/science` | `scripts/check_cases.sh --tests` : 208 tests ; [protocole](../science/protocol.md) ; troisième relecture du contradicteur en cours |
| E0 | Réemploi de GazFlow et cadre d'interface | 1 | à faire | | |
| E2 | Lecture des rasters | 1 | à faire | | |
| E3 | Format des champs | 1 | à faire | | |
| E4 | Chaîne de contrats | 1 | à faire | | |
| E7 | CI réaliste | 1 | à faire | | |
| R-D1 | Référence du produit, parcours et structure des écrans | 1 | à faire | | |
| R-B3 | Code tiers servant d'oracle | 2, peut commencer en vague 1 | en cours | branche `feat/science` | [Décision 0011](../architecture/adr/0011-code-tiers-oracle.md) proposée : premier code non qualifié, échec conservé (`validation/reports/gates/r0/code-tiers/`) ; second code en cours de qualification |
| R-B2 | Corpus, références et seuils | 2 | en cours | branche `feat/science` | 26 cas à l'état de brouillon, références analytiques et programmes de résidu (accord du contradicteur) ; seuils non posés : second calcul de l'oracle et accord en attente |
| R-C2 | Sites candidats | 2 | à faire | | |
| E1 | Moteur de rendu | 2 | à faire | | |
| E5 | Portabilité du binaire | 2 | à faire | | |
| E6 | Bibliothèque de courbes | 2 | à faire | | |
| R-D2 | Personas, missions d'usage et `README.md` complet | 1 et 2 | à faire | | |
| R-D3 | Maquettes détaillées, maquette interactive et revue | 2 | à faire | | |
| R-SYN | Dossier de décision et affermissement des plans | Synthèse | à faire | | |

## Phases suivantes

Leurs lots sont ajoutés ici par le pilote à l'entrée de chaque phase, quand le plan est affermi.
