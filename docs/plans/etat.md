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
| V | Fil vertical jetable | 1 | en cours | branche `feat/essais-techniques` | [Décision proposée](../architecture/adr/fil-vertical.md) |
| R-A1 | Schéma 2D et prototype d'oracle | 1 | en cours | [n° 9](https://github.com/Improba/hydroflow/pull/9) | [Décision 0010](../architecture/adr/0010-schema-2d.md), corrections de bord et de marche sèche testées, accord formel en attente |
| R-A2 | Fiches de modèle, limites et trajectoire 3D | 1 et 2 | en cours | [n° 9](https://github.com/Improba/hydroflow/pull/9) | [Fiches et limites](../science/limits.md), contrôles des notices, [physique unifiée et vagues](../science/precision-adaptable.md) avec deux essais recoupés |
| R-B1 | Outillage de validation et protocole | 1 | en cours | [n° 9](https://github.com/Improba/hydroflow/pull/9) | 228 tests Rust, [protocole](../science/protocol.md), minimum des pentes successives et vérification de provenance, nouvelle relecture à obtenir |
| E0 | Réemploi de GazFlow et cadre d'interface | 1 | en cours | branche `feat/essais-techniques` | [Décision proposée](../architecture/adr/cadre-interface.md) |
| E2 | Lecture des rasters | 1 | en cours | branche `feat/essais-techniques` | [Décision proposée](../architecture/adr/lecture-rasters.md) |
| E3 | Format des champs | 1 | en cours | branche `feat/essais-techniques` | [Décision proposée](../architecture/adr/format-champs.md) |
| E4 | Chaîne de contrats | 1 | en cours | branche `feat/essais-techniques` | [Décision proposée](../architecture/adr/chaine-contrats.md) |
| E7 | CI réaliste | 1 | fait | [n° 10](https://github.com/Improba/hydroflow/pull/10) | [Mesures](../../validation/reports/gates/r0/e7-ci.json) |
| R-D1 | Référence du produit, parcours et structure des écrans | 1 | en cours | [5](https://github.com/Improba/hydroflow/pull/5) | |
| R-B3 | Code tiers servant d'oracle | 2, peut commencer en vague 1 | en cours | [n° 9](https://github.com/Improba/hydroflow/pull/9) | [Décision 0011](../architecture/adr/0011-code-tiers-oracle.md), SERGHEI non qualifié, TELEMAC qualifié sur trois témoins, maillages du corpus à traiter |
| R-B2 | Corpus, références et seuils | 2 | en cours | [n° 9](https://github.com/Improba/hydroflow/pull/9) | 26 brouillons, [seuils refusés et contre-essais](../../validation/reports/gates/r0/seuils/README.md), aucun seuil figé |
| R-C2 | Sites candidats | 2 | en cours | | [Note et rapports d’essai](../data/sites.md) |
| E1 | Moteur de rendu | 2 | à faire | | |
| E5 | Portabilité du binaire | 2 | à faire | | |
| E6 | Bibliothèque de courbes | 2 | à faire | | |
| R-D2 | Personas, missions d'usage et `README.md` complet | 1 et 2 | à faire | | |
| R-D3 | Maquettes détaillées, maquette interactive et revue | 2 | à faire | | |
| R-SYN | Dossier de décision et affermissement des plans | Synthèse | à faire | | |

## Phases suivantes

Leurs lots sont ajoutés ici par le pilote à l'entrée de chaque phase, quand le plan est affermi.
