# Ce qu'HydroFlow reprend de GazFlow

Inventaire de l'essai E0, fait le 29 décembre 2026 sur la révision `1ca02397` de GazFlow. Les chemins sont relatifs à la racine de GazFlow. Les comptes viennent d'un programme : [e0-inventaire.json](../../validation/reports/gates/r0/e0-inventaire.json). Les recommandations sont un jugement après lecture du code.

## En bref

- **À reprendre presque tel quel :** la fenêtre de bureau, son protocole avec le moteur et la protection du serveur local. Un essai l'a vérifié.
- **À adapter :** la fabrication des installateurs, la recette de l'application installée, le budget de processeur et le banc de performance.
- **À lire sans copier :** la file de calculs, le flux de progression, les contrats, la carte et le style.
- **Le front n'apporte presque rien de réutilisable.** Il compte 17 786 lignes hors tests et types générés. Sur ses 45 composants, 39 dépendent de la bibliothèque Quasar, et presque tous portent des notions de réseau de gaz.

## Briques

« Métier » est la part des lignes non vides qui contiennent un mot du gaz ou des études de réseau. C'est un indicateur de vocabulaire : il ne voit pas un couplage écrit sans ces mots. « À toucher » compte les lignes qui portent ce vocabulaire ou le nom du produit : c'est un minimum.

| Brique | Chemins principaux | Lignes | Métier | À toucher | Coût estimé | Avis |
|---|---|---|---|---|---|---|
| Fenêtre de bureau (Tauri 2) | `desktop/src/`, `desktop/tauri.conf.json`, `desktop/capabilities/` | 684 | 1,1 % | 29 | faible | **reprendre** |
| Protection du serveur local | `back/crates/gazflow-server/src/api/site.rs`, `origin.rs` | 535 | 0,6 % | 14 | faible | **reprendre** |
| Pont entre l'interface et la fenêtre | `front/src/services/desktop.ts`, `front/src/utils/downloadBlob.ts` | 164 | 2,0 % | 5 | faible | adapter |
| Budget de processeur | `back/crates/gazflow-server/src/cpu_budget.rs` | 374 | 0 % | 5 | faible | adapter |
| Banc de performance alterné | `scripts/compare-bench.py`, `scripts/bench-ci.sh` | 567 | 2,0 % | 13 | faible | adapter |
| Installateurs Linux et Windows | `deployment/desktop/`, `.github/workflows/desktop.yml` | 563 | 10,4 % | 76 | moyen | adapter |
| Recette de l'application installée | `deployment/desktop/try_app.py` | 263 | 11,4 % | 27 | faible | adapter |
| Entrée du serveur et routeur | `back/crates/gazflow-server/src/main.rs`, `api/mod.rs` | 436 | 6,7 % | 58 | faible | s'inspirer |
| File de calculs et progression | `store/jobs.rs`, `api/v2/transient/stream.rs`, `queue.rs` | 980 | 5,7 % | 54 | sous-estimé | s'inspirer |
| Base locale et sauvegarde | `store/mod.rs`, `store/backup.rs` | 709 | 7,1 % | 48 | sous-estimé | s'inspirer |
| Contrats | `docs/contracts/`, `scripts/check-openapi-v2.py`, `front/src/services/apiV2.ts` | 6 161 | 14,3 % | 949 | élevé | s'inspirer |
| Carte | `front/src/components/CesiumViewer.vue`, `front/src/utils/mapCamera.ts`, `mapLod.ts` | 1 714 | 21,4 % | 336 | élevé | s'inspirer |
| Courbes | `front/src/components/transient/AnalysisChart.vue` | 948 | 13,0 % | 117 | moyen | s'inspirer |
| Style et coquille | `front/src/css/app.scss`, `front/src/layouts/StudiesLayout.vue` | 491 | 4,6 % | 28 | sous-estimé | s'inspirer |
| CI et scripts | `.github/workflows/ci.yml`, `scripts/ci.sh` | 405 | 15,4 % | 79 | moyen | s'inspirer |
| Déploiement web | `deployment/web/`, `docker/` | 193 | 5,8 % | 48 | faible | s'inspirer |
| Ligne de temps | `front/src/components/transient/TransientTimeline.vue`, `useReplayDay.ts` | 458 | 14,5 % | 64 | moyen | ne pas reprendre |
| Comptes et accès protégé | `api/access.rs`, `store/access.rs` | 1 169 | 1,9 % | 25 | sans objet | ne pas reprendre |
| Bibliothèques natives du gaz | `deployment/desktop/ipopt-windows.Dockerfile`, `python-windows.json` | 128 | 23,5 % | 28 | sans objet | ne pas reprendre |

« Sous-estimé » : le compte est bas, mais la lecture montre une structure liée au gaz ou à Quasar. Il faudrait réécrire, pas renommer.

## Ce que l'essai de reprise a montré

La fenêtre et les deux modules de protection ont été copiés, renommés, puis branchés sur un faux moteur sans calcul. Le détail est dans `essai_de_reprise` du fichier de mesures.

- Les deux modules de serveur ont compilé seuls, sans changer leur logique. Leurs 6 tests passent, comme les 3 tests de la fenêtre.
- Dans un conteneur Ubuntu 24.04 vierge, la fenêtre a lancé le moteur, reçu son port, ouvert l'interface et appelé l'API. À sa fermeture, le moteur s'est arrêté.
- Les versions récentes d'un greffon Tauri exigent Rust 1.94. GazFlow donne à la fenêtre son propre compilateur et son propre verrou de dépendances : à garder, car le moteur ne doit pas dépendre de Tauri.

Aucun installateur n'a été construit, et rien n'a été essayé sous Windows.

## Brique par brique

**Fenêtre.** Elle lance le même serveur que la version web, sur l'interface locale. Le moteur annonce son port par une ligne sur sa sortie, et la fin de son entrée standard l'arrête, même si la fenêtre s'interrompt brutalement. Un secret tiré au hasard réserve l'accès à la fenêtre. À retirer : les variables des bibliothèques numériques du gaz et la copie du réseau d'exemple.

**Protection du serveur local.** `site.rs` sert l'interface et vérifie le secret. `origin.rs` refuse les requêtes venues d'autres sites et les noms d'hôte inconnus. HydroFlow en a besoin dès que son API écoute sur la machine, avant même d'avoir une fenêtre.

**Installateurs.** À garder : l'image de construction ancienne, qui élargit les systèmes pris en charge, les notices de licences générées, et l'essai d'installation puis de désinstallation. À retirer dans `build.py` : IPOPT, l'interpréteur Python et l'exemple téléchargé. Le flux dure bien plus que cinq minutes : il reste hors de la CI des PR.

**File et progression.** Trois idées à reprendre : un calcul réservé pour une durée limitée et repris après une coupure, une même demande qui ne crée pas deux calculs, et un flux qui se rejoue depuis l'archive. En revanche, le flux garde tous ses messages en mémoire et chaque message contient un pas complet. Pour un champ 2D, il faut envoyer l'avancement seul et lire les champs à part.

**Contrats.** GazFlow écrit sa description d'API à la main (4 966 lignes) et en dérive les types. HydroFlow vise l'inverse, une définition unique en Rust (essai E4). La vérification des réponses réelles du serveur contre le contrat est à garder.

**Carte.** Le composant affiche des points et des lignes de réseau, pas un champ. Il lit directement les magasins de données du gaz. À retenir : ses précautions de destruction et de redimensionnement. À ne pas reproduire : 672 lignes dans un seul fichier.

**Courbes.** `AnalysisChart.vue` est générique, en 100 lignes de SVG, avec des points accessibles au clavier. Il ne convient pas aux séries denses. Son accès au clavier est un bon modèle.

**CI.** Celle de GazFlow a des étapes prévues pour 60 à 90 minutes : elle ne se transpose pas dans un budget de cinq minutes. À garder : les types générés comparés au dépôt et la mesure alternée des performances, à lancer hors des PR.

## Conditions de reprise à vérifier

Cet inventaire chiffre une option technique. Il ne vaut aucune autorisation de réutiliser le code.
Avant toute reprise, vérifier les droits sur chaque brique et ses dépendances, les conditions
de distribution de WebKitGTK selon le type de paquet, puis consigner la source et la révision.
Les bibliothèques de calcul du gaz restent hors du périmètre. Aucun fichier de GazFlow
ne fait partie du livrable.
