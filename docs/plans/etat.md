# État d'avancement

> Ce fichier dit où en est le travail, lot par lot, pour les phases ouvertes. Il est mis à jour dans la PR de chaque lot. Une session neuve le lit avant toute chose (voir « Reprendre après une interruption » dans [lancement.md](lancement.md)).
> États possibles : `à faire`, `en cours`, `fait`, `reporté`. L'état d'un lot se lit aussi sur sa PR, qui dit la même chose : aucune branche ni PR, à faire ; PR en brouillon ou ouverte, en cours ; PR fusionnée, fait ; PR fermée avec sa raison, reporté, la raison disant s'il est abandonné ([conventions.md](conventions.md), section 11). La ligne d'un lot est mise à jour par sa propre PR.

## Phase en cours

S0 en cours de relecture. Les cinq lots partagent la même PR à la demande du porteur.

## S0, socle du dépôt ([plan](s0.md))

| Lot | Titre | État | PR | Preuve |
|---|---|---|---|---|
| S0-5 | Relevé des accès, du second fournisseur et de la machine de référence | en cours | [#2](https://github.com/Improba/hydroflow/pull/2) | [Accès et machine](../testing.md), [essai API](https://github.com/Improba/hydroflow/pull/1) |
| S0-1 | Contrôle de la référence du produit et index | en cours | [#2](https://github.com/Improba/hydroflow/pull/2) | Empreintes identiques et recherche de noms dans la PR, [index](../README.md) |
| S0-2 | Contrôles et job `hygiene` | en cours | [#2](https://github.com/Improba/hydroflow/pull/2) | Journal de scripts/ci.sh et deux refus GitHub cités dans la PR |
| S0-3 | Fichiers de tête et règles écrites | en cours | [#2](https://github.com/Improba/hydroflow/pull/2) | [Documentation](../README.md) et contrôle de transcription dans la PR |
| S0-4 | Script de nettoyage et étiquette du projet | en cours | [#2](https://github.com/Improba/hydroflow/pull/2) | Témoins de nettoyage et compte rendu dans la PR |

Les lots sont listés dans l'ordre où ils s'exécutent : S0-5 passe en premier, puis S0-1, puis S0-2, puis S0-3 et S0-4.

## R0, consolidation ([plan](r0.md), [essais](r0-essais.md), [produit](r0-produit.md))

| Lot | Titre | Vague | État | PR | Preuve |
|---|---|---|---|---|---|
| R-C1 | Accès aux données et extrait réel | 1 | à faire | | |
| V | Fil vertical jetable | 1 | à faire | | |
| R-A1 | Schéma 2D et prototype d'oracle | 1 | à faire | | |
| R-A2 | Fiches de modèle, limites et trajectoire 3D | 1 et 2 | à faire | | |
| R-B1 | Outillage de validation et protocole | 1 | à faire | | |
| E0 | Réemploi de GazFlow et cadre d'interface | 1 | à faire | | |
| E2 | Lecture des rasters | 1 | à faire | | |
| E3 | Format des champs | 1 | à faire | | |
| E4 | Chaîne de contrats | 1 | à faire | | |
| E7 | CI réaliste | 1 | à faire | | |
| R-D1 | Référence du produit, parcours et structure des écrans | 1 | à faire | | |
| R-B3 | Code tiers servant d'oracle | 2, peut commencer en vague 1 | à faire | | |
| R-B2 | Corpus, références et seuils | 2 | à faire | | |
| R-C2 | Sites candidats | 2 | à faire | | |
| E1 | Moteur de rendu | 2 | à faire | | |
| E5 | Portabilité du binaire | 2 | à faire | | |
| E6 | Bibliothèque de courbes | 2 | à faire | | |
| R-D2 | Personas, missions d'usage et `README.md` complet | 1 et 2 | à faire | | |
| R-D3 | Maquettes détaillées, maquette interactive et revue | 2 | à faire | | |
| R-SYN | Dossier de décision et affermissement des plans | Synthèse | à faire | | |

## Phases suivantes

Leurs lots sont ajoutés ici par le pilote à l'entrée de chaque phase, quand le plan est affermi.
