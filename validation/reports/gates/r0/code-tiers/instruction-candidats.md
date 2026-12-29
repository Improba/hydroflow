# R-B3, étape 1 : instruction des codes tiers candidats

Date : 29 décembre 2026. Rédigé par un agent (Opus) pour le lot R-B3 du plan `docs/plans/r0.md`. Aucune archive n'a été téléchargée et rien n'a été installé. Seuls des README, des pages de documentation, des fichiers LICENSE, des fichiers de configuration de cas et des articles ont été lus ; aucun fichier source de solveur n'a été ouvert.

Statuts employés : **source consultée** (l'adresse indiquée a été ouverte et dit ce qui est écrit), **relevé indirect** (tiré d'une source secondaire, d'un titre d'article ou d'un moteur de recherche, sans lecture du passage original), **non vérifié** (connaissance antérieure non recoupée ce jour).

Point d'attention transversal : le plan (section 5) attend du code tiers qu'il attrape des erreurs communes aux modèles de langage. Le dépôt d'ANUGA contient depuis le 29 mars 2026 un fichier `CLAUDE.md` et un dossier `claude/` (source consultée : historique GitHub du fichier), ce qui indique un développement assisté par agents depuis la version 3.3.0. Pour ANUGA, une version antérieure (3.2.0 du 22 septembre 2025) est donc préférable. Aucun fichier de ce type n'a été vu à la racine de SERGHEI v2.1.0, TELEMAC v9.1.2, GeoClaw v5.15.0 ni TRITON 2.1.1.

## 1. Table comparative

| Candidat | Licence (fichier lu) | Version figée la plus récente | Famille numérique | Construction CPU en Docker | Chiffres publiés écrits | Nos contrôles avec fichiers fournis |
|---|---|---|---|---|---|---|
| SERGHEI-SWE | BSD 3 clauses | v2.1.0 (étiquette du 14/02/2025) ; archives Zenodo avec MD5 | Volumes finis ordre 1, solveur de Riemann augmenté de type Roe, Euler explicite, grille cartésienne uniforme : même famille, flux différent | Moyenne : CMake, C++, Kokkos (sous-module), PnetCDF, MPI | Oui : tables 2, 3, A1, A2 de l'article GMD 2023 | Lac au repos (bosse émergée), Stoker, Ritter (paramètres écrits), bosses, MacDonald, Thacker plan ; Malpasset dans l'article |
| TELEMAC-2D (TELEMAC-MASCARET) | GPL v3 | v9.1.2 (01/10/2026) | Éléments finis par défaut ; volumes finis en option (HLLC ordre 1, cinétique, Roe, WAF) sur triangles : les deux familles | Moyenne à lourde : Fortran, Python, CMake, MPI et METIS optionnels | Mesures de Malpasset en table ; fichiers de résultats de référence par cas | Ritter, Stoker, Thacker, bosse, frottement uniforme, Malpasset |
| ANUGA | Apache 2.0 | 4.2.0 (13/11/2026) ; 3.2.0 (22/09/2025) recommandée ; roues PyPI avec SHA-256 | Volumes finis sur triangles, flux central-upwind de Kurganov, Noelle et Petrova, reconstruction linéaire limitée, Euler explicite : famille différente | Facile : Python, roues binaires, `docker/Dockerfile.cpu` fourni | Affirmation écrite seulement (« exact to numerical precision » pour le lac au repos) | Lac au repos avec île escarpée, bosse immergée, Stoker, Ritter, transcritiques, MacDonald, paraboloïde |
| GeoClaw (Clawpack) | BSD 3 clauses | v5.15.0 (13/12/2026) ; sdist PyPI avec SHA-256 | Volumes finis de type Godunov, propagation d'ondes d'ordre 2, solveur de Riemann augmenté, maillage adaptatif : famille voisine, ordre différent | Facile à moyenne : gfortran, make, Python | Non : fichiers de non-régression produits par le code | Thacker plan (`bowl-slosh`) seulement |
| TRITON | BSD 3 clauses | 2.1.1 (14/08/2026), archive avec `.sha256` et sous-modules inclus | Volumes finis ordre 1, Roe augmenté, grille cartésienne (relevé indirect) : même lignée que SERGHEI | Moyenne : CMake, Kokkos et yaml-cpp inclus, `Dockerfile` fourni | Non vérifié | Paraboloïde, rupture circulaire |
| FullSWOF_2D | CeCILL-V2 (article ; fichier non lisible) | 1.09.02 du 09/07/2020 (relevé indirect) | Volumes finis, HLL, reconstruction hydrostatique, MUSCL, Heun ordre 2 : même famille | Facile (C++, make) si on obtient les sources | Non (figures seulement) | Lac au repos, Ritter, Thacker, MacDonald, Malpasset (article) |
| Basilisk | GPL v3 | Pas de version : dépôt darcs ou archive « la plus récente » | Central-upwind de Kurganov, reconstruction hydrostatique d'Audusse, prédicteur-correcteur, arbre adaptatif | Facile (C99, make), mais figer exige une empreinte darcs | Non vérifié | Parabole, bosse 2D, problème de Riemann, assèchement |
| LISFLOOD-FP | GPL v2 (métadonnées Zenodo) | 8.3 (13/10/2026), zip Zenodo avec MD5 | FV1 (Godunov ordre 1, relevé indirect), inertiel local, DG2 | Non vérifié | Non vérifié | Non vérifié |
| Iber | Gratuit, licence du code non établie | Non vérifié | Non vérifié | Windows, inscription requise | Non vérifié | Écarté |

## 2. Détail par candidat

### 2.1 SERGHEI-SWE

**Licence.** Source consultée : `https://gitlab.com/serghei-model/serghei/-/raw/master/LICENSE`. Texte BSD 3 clauses (« Copyright 2019 SERGHEI-Workgroup »). Elle autorise l'usage sans condition ; les obligations ne portent que sur la redistribution du code ou de binaires. Exécuter le code dans une image privée et ne verser dans notre dépôt que des résultats chiffrés ne déclenche aucune obligation. Les archives Zenodo portent la mention « other-open », mais le fichier LICENSE fait foi.

**Version figée.** Source consultée : API GitLab (`/projects/serghei-model%2Fserghei/repository/tags`). Dernière étiquette de version : `v2.1.0`, commit du 14/02/2025. D'autres étiquettes de développement sont plus récentes (`dev-serghei-enum-clean`, 28/08/2026). Dernière activité du dépôt : 29/12/2026. Archives Zenodo (source consultée, API `zenodo.org/api/records/8159947/versions`) : v1.0 (7041423, MD5 `a974cc21475fe3eaf89a0e174ffadcf2`), v1.2.0 (8159947, MD5 `7383983422d62ae296e41f19af39a6b8`), v2.0.0 (13166466, MD5 `abfabfeabede7802ec0c152c33b6c5fc`). Point à vérifier à l'étape 2 : le README indique que Kokkos, KokkosKernels et PnetCDF sont des sous-modules ; une archive sans sous-modules exigerait un clonage récursif à la construction.

**Schéma.** Source consultée : Caviedes-Voullième et al. (2023), GMD 16, 977-1008, `https://doi.org/10.5194/gmd-16-977-2023`, section 2. « First-order accurate upwind finite-volume scheme with a forward Euler time integration » sur grille cartésienne uniforme ; flux par solveurs de Riemann augmentés fondés sur la linéarisation de Roe ; frottement de Manning (Chézy et Darcy-Weisbach possibles) avec discrétisation décentrée ; positivité assurée par le solveur augmenté ; CFL ≤ 0,5. C'est la même famille que notre hypothèse (volumes finis ordre 1, Euler, cartésien, CFL 0,5), avec un flux différent (Roe augmenté au lieu de HLLC) et un équilibre obtenu par le solveur augmenté plutôt que par reconstruction hydrostatique. Il convient donc pour des niveaux d'erreur à maillage égal ; il est peu indépendant.

**Construction.** Source consultée : README du dépôt. CMake, compilateur C++, Kokkos (backend OpenMP ou Serial pour un CPU), KokkosKernels, PnetCDF (le README recommande le paquet du système), MPI (lancement `mpirun -n N ./serghei inputDir/ outputDir/ M`, exécution sans `mpirun` possible). Difficulté estimée : moyenne, une à deux heures de mise au point ; Debian et Ubuntu fournissent un paquet PnetCDF (relevé indirect). Le réseau n'est nécessaire qu'à la construction ; l'exécution lit et écrit des fichiers locaux.

**Cas publiés et chiffres écrits.** Source consultée : texte du PDF de l'article (extraction `pdftotext`).

- Table 2 (section 4.1, 1000 cellules, SWASHES 1.03) : « Fig. 4 » lac au repos avec bosse émergée, L1 = L2 = L∞ = 0,0 m ; « Fig. 5 (left) » écoulement transcritique dans un canal de MacDonald, L1 = 0,68584 m, L2 = 0,01909 m, L∞ = 0,0015 m ; « Fig. 5 (right) » L1 = 1,02096, L2 = 0,06826, L∞ = 0,0622 m.
- Table 3 (section 4.2, Ritter, hL = 0,005 m, hR = 0, domaine de 10 m, barrage à x0 = 5 m, durée 6 s, sans frottement) : pour n = 1000 cellules, L1(h) = 0,00396 m, L2(h) = 0,00645 m, R(h) = 0,6, L1(u) = 0,138 m/s ; pour n = 10 000, L1(h) = 0,00068 m, R(h) = 0,76.
- Table A2 (annexe A3, Stoker, hL = 0,005 m, hR = 0,001 m, 10 m, x0 = 5 m, 6 s) : n = 1000, L1(h) = 0,00265 m, L2(h) = 0,00932 m, R(h) = 0,79.
- Table A1 : bosses (Fig. A2) et canaux (Fig. A3, A4), par exemple « Fig. A2 (top left) » L1 = 0,371 m, L∞ = 0,06984 m.
- Définition des normes (annexe A, équation A3) : L⟨n⟩ = (Σ|x_i|^n)^(1/n), **sans pondération par la taille de maille**. Nos erreurs L1 devront être converties dans cette convention avant comparaison.
- Malpasset (section 6.2) et Thacker (section 4.3, h0 = 0,1 m, a = 1 m, L = 4 m, δx = 0,01 m, trois périodes de 2,242851 s) : résultats en figures seulement.

**Fichiers d'entrée.** Source consultée : API GitLab de `serghei-model/serghei_testcases`. La branche actuelle a été vidée en 2024 (« removed cases moved to serghei-tests ») et le dépôt `serghei-model/serghei-tests` répond 404 sans authentification ce jour. L'état antérieur, commit `3e009188b35708d67159c2024a09305413575cd7` (avant le 01/08/2024), contient notamment `ShallowWater/SWASHES/steady_state/bumps/rest/emerged/input` avec `ReferenceData`, `bumps/supercritical/{shock,no-shock}`, `flumes/long-channel/...`, `Analytical/LakeAtRest1`, `Analytical/dambreakX_4_1` (avec sorties de référence `unitTest/output.nc`), `Analytical/frictionless-macdonald` (avec solution analytique en CSV), `Analytical/paraboloidPlanar/nx400..nx3200` (avec solutions analytiques en `.asc`), `Analytical/steadyPlane`. L'archive Zenodo 7041392 « Test cases for SERGHEI v1.0 » (CC-BY-4.0, 403 Mo, MD5 `3adb4855d67123ccf254a4372e9f9815`) est la copie figée citée par l'article ; son contenu n'a pas pu être listé (aperçu Zenodo sans réponse). Le cas de Ritter de la table 3 n'a pas été identifié parmi ces dossiers : non vérifié.

**Nos contrôles.** Lac au repos avec île : oui en 1D (bosse émergée SWASHES) ; Stoker : oui (paramètres écrits, dossier `dambreakX_4_1` probable, non vérifié) ; Ritter : paramètres écrits, entrées non identifiées ; bosse transcritique : oui ; MacDonald : oui ; écoulement uniforme avec Manning : `steadyPlane` probable, non vérifié ; Thacker 2D plan : oui ; Malpasset : article, entrées non vérifiées.

**Entrées et sorties.** Entrées en fichiers texte (`parameters.input`, `sw.input`, `dem.input`, `hini.input`), dont des grilles au format raster ASCII. Sorties en NetCDF (`output.nc`, via PnetCDF) et séries texte (`line0_h.out`, `domainTimeSeries.out`) : une erreur L1 se calcule avec n'importe quel lecteur NetCDF, sans lire le code.

### 2.2 TELEMAC-2D (suite TELEMAC-MASCARET)

**Licence.** Source consultée : `https://gitlab.pam-retd.fr/otm/telemac-mascaret/-/raw/v9.1.2/LICENSE.txt`, GNU GPL version 3. La GPL ne restreint pas l'exécution ; ses obligations portent sur la distribution d'œuvres dérivées. L'image figée reste locale et n'est pas distribuée ; les résultats chiffrés ne sont pas une œuvre dérivée. Si l'image devait un jour être publiée, il faudrait fournir les sources correspondantes.

**Version figée.** Source consultée : API GitLab du dépôt. Étiquettes `v9.1.2` (01/10/2026), `v9.1.1` (20/05/2026), `v9.1.0` (15/12/2025). Dernière activité : 27/12/2026. Empreinte d'archive publiée : non vérifié ; on figera par l'identifiant de commit de l'étiquette.

**Schéma.** Source consultée : documents de validation `examples/telemac2d/{dambreak,thacker,bump,malpasset,friction}/doc/*.tex` à l'étiquette v9.1.2. Les cas sont calculés avec plusieurs schémas : « Wave Eq. FE » ou « Saint-Venant FE » (caractéristiques, schéma N par arêtes NERD, ERIA, LIPS) et « Saint-Venant FV » (« HLLC order 1 », « Kinetic order 1 », « Kinetic order 2 », « ROE order 1 », WAF), sur maillage triangulaire. Le cas `t2d_ritter-hllc.cas` (lu) déclare `EQUATIONS = 'SAINT-VENANT FV'`, `FINITE VOLUME SCHEME = 5`, `DESIRED COURANT NUMBER = 0.8`. Le traitement sec et mouillé en volumes finis par reconstruction hydrostatique : non vérifié. TELEMAC offre donc à la fois un oracle de la même famille de flux (HLLC ordre 1, mais sur triangles) et un oracle d'une famille différente (éléments finis).

**Construction.** Relevé indirect (fichiers `CMakeLists.txt`, `systel.cfg.in`, `env_template.sh` présents à la racine) : Fortran (gfortran), Python 3 avec NumPy, SciPy et Matplotlib pour les scripts, MPI et METIS facultatifs. Difficulté estimée : moyenne à lourde (deux à quatre heures). Exécution sans réseau possible.

**Cas publiés.** Source consultée.

- `examples/telemac2d/dambreak` : Ritter et Stoker dans un canal de 16 m sur 0,45 m, sans frottement, durées 2,5 s (Ritter) et 1,5 s (Stoker) ; erreurs L1, L2, L∞ en figures seulement ; fichiers de résultats de référence `f2d_ritter-hllc.slf`, `f2d_stoker-hllc.slf` et un par schéma.
- `examples/telemac2d/thacker` : `analytical.slf` et `f2d_thacker-hllc1.slf` etc.
- `examples/telemac2d/malpasset/doc/malpasset.tex` : table écrite des points P6 à P14 (coordonnées, distance au barrage, « Measured Max water depth » de 40,3 à 5,4), et `f2d_malpasset-hllc.slf`. C'est le seul candidat qui fournit Malpasset avec maillage, fichiers et mesures écrites dans le dépôt.
- `examples/telemac2d/friction` : écoulement avec lois de frottement équivalentes, Manning n = 0,0312012572 s/m^(1/3), schémas FE et FV HLLC.

Le rôle des fichiers `f2d_*.slf` comme résultats de référence des scripts `vnv_*.py` est un relevé indirect (non lu dans le code).

**Nos contrôles.** Stoker, Ritter, Thacker (variante non vérifiée), bosse, frottement uniforme, Malpasset : oui. Lac au repos avec île et MacDonald : non vérifié.

**Entrées et sorties.** Entrées : fichier de paramètres `.cas` (mots-clés lisibles), maillage Selafin `.slf`, conditions aux limites `.cli`, sous-programmes utilisateur Fortran pour les conditions initiales particulières. Sorties Selafin (format binaire documenté) et fichiers texte formatés (le cas Ritter écrit `error_L1.txt`, `error_L2.txt`, `error_Linf.txt`). Pour calculer nous-mêmes une erreur, il faudra un lecteur Selafin écrit d'après la documentation du format, ou une exportation par les outils Python de TELEMAC exécutés dans l'image.

### 2.3 ANUGA

**Licence.** Source consultée : `https://github.com/anuga-community/anuga_core/blob/4.2.0/LICENSE.txt`, Apache License 2.0 (Australian National University et Geoscience Australia). Aucune obligation pour une simple exécution.

**Version figée.** Source consultée : API GitHub et PyPI. Versions 4.2.0 (13/11/2026), 3.3.0 (30/03/2026), 3.2.0 (22/09/2025), 3.1.9 (26/06/2022). Roues manylinux x86_64 sur PyPI avec SHA-256, par exemple `anuga-4.2.0-cp312-...whl` : `043ad166b1ca8218f3696f079e5fcfcf89e21eaca5f48a1ae16cff4b72169df3`. Dépôt très actif (dernier envoi le 29/12/2026). Voir le point d'attention sur `CLAUDE.md` en tête de document.

**Schéma.** Source consultée : `docs/source/mathematical_background.rst` (étiquette 4.2.0). Volumes finis sur triangles ; « second-order piecewise-linear reconstruction » limitée (MinMod) ; « central-upwind scheme of Kurganov, Noelle & Petrova » ; « explicit Euler scheme with adaptive timestep » ; frottement de Manning ; limitation de vitesse près des fronts secs. Famille différente de la nôtre par le maillage, le flux et l'ordre.

**Construction.** Source consultée : `docker/README.md` et métadonnées PyPI. Image `anuga:cpu` fondée sur `python:3.12-slim` à partir de la roue PyPI ; dépendances numpy ≥ 2, netCDF4, scipy, meshpy, pymetis, pyproj, dill, matplotlib, xarray. Difficulté : faible. Exécution sans réseau possible une fois les roues installées.

**Cas publiés.** Source consultée : arborescence `validation_tests/` à l'étiquette 4.2.0. Dossier `analytical_exact` : `lake_at_rest_steep_island`, `lake_at_rest_immersed_bump`, `dam_break_dry`, `dam_break_wet`, `mac_donald_short_channel`, `paraboloid_basin`, `parabolic_basin`, `transcritical_with_shock`, `transcritical_without_shock`, `subcritical_over_bump`, `supercritical_over_bump`, `trapezoidal_channel`, etc. Chaque dossier contient un script de simulation, une solution analytique et un `results.tex`. Les documents ne publient aucun chiffre d'erreur : seulement des figures et, pour `lake_at_rest_steep_island/results.tex`, la phrase écrite « newer versions should be exact to numerical precision ». Les seuils numériques sont dans les scripts `validate_*.py`, qui sont du code et n'ont pas été lus. Pas de Malpasset (cas réels : Merewether, Patong, Towradgi).

**Nos contrôles.** Lac au repos avec île, Stoker, Ritter, bosse transcritique, MacDonald : oui. Thacker plan : non vérifié (`paraboloid_basin` présent). Manning uniforme : non vérifié. Malpasset : non.

**Entrées et sorties.** Entrées en scripts Python (l'agent d'exécution les lance sans les modifier). Sorties `.sww` (NetCDF) aux sommets et centres des triangles.

### 2.4 GeoClaw (Clawpack)

**Licence.** Source consultée : `https://github.com/clawpack/geoclaw/blob/v5.15.0/LICENSE`, BSD 3 clauses (« Copyright (c) 1994-2018, Clawpack Developers »).

**Version figée.** Source consultée : API GitHub et PyPI. `v5.15.0` (13/12/2026) ; sdist `clawpack-5.15.0.tar.gz`, SHA-256 `5093b293660a847452d11d5ee211ef63a8e7b8c340ef7016efd358693f7cca3f`. Dernier envoi sur GeoClaw : 21/12/2026.

**Schéma.** Relevé indirect (titres des articles listés sur `depts.washington.edu/clawpack/geoclaw` : George 2008, « Augmented Riemann Solvers for the Shallow Water Equations over Variable Topography with Steady States and Inundation » ; LeVeque, George et Berger 2011, Acta Numerica) et source consultée pour la phrase « Robust Riemann solvers are used that allow for dry cells adjacent to wet cells » (`clawpack.org/geoclaw.html`). Méthode de propagation d'ondes d'ordre 2 avec limiteurs et maillage adaptatif : non vérifié dans le texte. Famille voisine par le solveur, différente par l'ordre et le maillage adaptatif.

**Construction.** Relevé indirect : gfortran, make, Python avec numpy, scipy, matplotlib. Difficulté faible à moyenne. Exécution sans réseau possible.

**Cas publiés.** Source consultée : `examples/tsunami/bowl-slosh/README.rst` (Thacker, surface plane dans un paraboloïde, a = 1, σ = 0,5, h0 = 0,1) avec `regression_data/` (séries aux jauges). Ces fichiers sont produits par le code lui-même : ils qualifient la reproductibilité, pas la justesse. Aucun autre de nos contrôles parmi les exemples.

**Sorties.** `fort.q` en ASCII ou binaire, NetCDF possible (`bowl-slosh-netcdf`), grilles fixes `fgout`.

### 2.5 TRITON

**Licence.** Source consultée : `https://github.com/triton-hydro/triton/blob/2.1.1/LICENSE`, BSD 3 clauses (UT-Battelle et Tennessee Technological University).

**Version figée.** Source consultée : README. Dépôt public de publication, aval de `code.ornl.gov/hydro/triton`. Version 2.1.1 (14/08/2026) ; archive `triton-2.1.1.tar.gz` avec fichier `.sha256` et sous-modules Kokkos et yaml-cpp inclus, donc construction sans réseau possible. `Dockerfile` fourni.

**Schéma.** Relevé indirect : article de référence Morales-Hernández et al. (2021), Environmental Modelling & Software 141, 105034. Volumes finis d'ordre 1 avec solveur de Roe augmenté sur grille cartésienne (non vérifié dans le texte). Même lignée d'auteurs que SERGHEI : ne pas prendre les deux.

**Cas.** `input/paraboloid`, `input/circular` et `test/reference/paraboloid/H_12_00.out` (référence produite par le code). Chiffres d'erreur publiés : non vérifié. Sorties ASCII, binaire, GeoTIFF.

### 2.6 FullSWOF_2D

**Disponibilité.** Source consultée ce jour : `https://www.idpoisson.fr/fullswof/` répond HTTP 503 ; `https://sourcesup.renater.fr/projects/fullswof-2d/` ne répond pas (délai dépassé à 40 s) ; l'ancienne adresse `univ-orleans.fr/mapmo/soft/FullSWOF/` renvoie une redirection puis 404. Software Heritage refuse les accès automatisés. Seules des copies non officielles existent sur GitHub (`simoonoses1/FullSWOF_2D`, modifiée en 2026 par un agent de codage, et d'autres sans licence déclarée). Dernière version officielle connue : 1.09.02 du 09/07/2020 (relevé indirect, extrait de recherche Software Heritage).

**Licence.** Source consultée : Delestre et al., « FullSWOF: A free software package for the simulation of shallow water flows », arXiv:1401.4125v3, section 5 : « distributed under the CeCILL-V2 (GPL-compatible) free software license ». Fichier LICENSE non lu (sources inaccessibles).

**Schéma.** Source consultée : même article, sections 4 et 5. Flux HLL par défaut (Rusanov, VFRoe-ncv, cinétique disponibles), reconstruction hydrostatique d'Audusse, reconstruction MUSCL ou ENO, Heun à l'ordre 2, frottement semi-implicite (Manning ou Darcy-Weisbach). C'est la famille la plus proche de notre hypothèse.

**Cas.** Section 6 : lac au repos avec bosse émergée, Ritter (hl = 0,005 m sur 0 à 5 m, 10 m, 6 s, 500 cellules en 1D), Thacker plan, MacDonald, Malpasset ; résultats en figures seulement.

**Conclusion.** Écarté : aucune source officielle téléchargeable aujourd'hui.

### 2.7 Basilisk

Source consultée : `basilisk.fr/src/COPYING` (GPL version 3), `basilisk.fr/src/INSTALL` (obtention par `darcs clone https://basilisk.fr/basilisk` ou archive `basilisk.tar.gz` « exactly the same version as with darcs », aucune étiquette de version ; C99 et make), `basilisk.fr/src/saint-venant.h` (documentation : reconstruction hydrostatique d'Audusse et al. 2004, prédicteur-correcteur générique, seuil sec par défaut 1e-10, arbre adaptatif ; tests `bore1.c`, `parabola.c`, `dry.c`, `bump2D.c`, `conical.c`). Flux de Kurganov : relevé indirect. Écarté en premier rang faute de version figée publiée et de chiffres écrits.

### 2.8 LISFLOOD-FP

Source consultée : notice Zenodo 13121119 « LISFLOOD-FP 8.3 hydrodynamic model » (13/10/2026, licence déclarée GPL-2.0, `LISFLOOD-FP-8.3.zip`, MD5 `abaa2e41b58f6c7df4443274bf130d4a`), qui mentionne les solveurs FV1, FV2 et DG2 et un moteur CUDA. Fichier LICENSE, schéma détaillé, dépendances et cas : non vérifiés. Sa vocation est la plaine d'inondation ; non retenu.

### 2.9 Iber

Relevé indirect (recherche web) : distribué gratuitement après inscription sur iberaula, pour Windows, moteur en Fortran ; aucune licence de code source ouverte trouvée. Écarté : pas un code ouvert.

### 2.10 SWASHES (état seulement)

Source consultée ce jour : `https://www.idpoisson.fr/swashes/` répond HTTP 503 ; `sourcesup.renater.fr/projects/swashes/` ne répond pas. SWASHES reste téléchargeable par PyPI : paquet `swashes` 1.5.0 du 25/04/2025, licence déclarée CECILL-2.0, archive source `swashes-1.5.0.tar.gz` avec SHA-256 `dac39c32073b20d451e6bc88d8fb69e757d1bb947c91165e7247b7cd8c3ce62c`, emballé par un tiers (dépôt `github.com/lrntct/swashes-python`) et repris par conda-forge (`swashes-feedstock`). Non utilisé comme dépendance, conformément à la consigne.

## 3. Recommandation

### Premier choix : SERGHEI-SWE v2.1.0

Raisons : c'est le seul candidat qui publie des erreurs chiffrées écrites (tables 2, 3, A1, A2) sur nos contrôles, avec la définition exacte des normes ; son schéma (volumes finis ordre 1, Euler explicite, grille cartésienne uniforme, CFL 0,5, Manning) permet de produire des niveaux d'erreur **à maillage égal** avec notre moteur ; sa licence BSD ne pose aucune condition ; il est maintenu (activité le 29/12/2026) et décrit dans un article à comité de lecture. Limites : flux de Roe augmenté et non HLLC, donc il donne un ordre de grandeur pour la famille, pas une valeur à reproduire au chiffre ; les entrées publiques sont dans l'historique d'un dépôt vidé ou dans l'archive Zenodo de la v1.0, et leur compatibilité avec la v2.1.0 est à vérifier. Si elle échoue, construire la v1.0 de Zenodo (empreinte MD5 publiée), qui est la version de l'article.

**Cas de qualification proposé.** Deux niveaux, tolérances écrites ici, avant toute exécution.

1. Lac au repos avec bosse émergée SWASHES, 1000 cellules (table 2, ligne « Fig. 4 » : L1 = L2 = L∞ = 0,0 m ; entrées `ShallowWater/SWASHES/steady_state/bumps/rest/emerged/input` au commit `3e009188`). Tolérance : L∞ sur la cote de surface ≤ 1e-12 m, et débit unitaire ≤ 1e-12 m²/s. Motif : l'article écrit 0,0 en double précision ; 1e-12 laisse la place aux arrondis du compilateur. Ce niveau est peu discriminant, il sert de témoin d'installation.
2. Ritter, 1000 cellules, paramètres écrits en section 4.2 (hL = 0,005 m, hR = 0, 10 m, x0 = 5 m, 6 s, sans frottement), entrées écrites par l'agent d'exécution d'après ce texte si elles ne figurent pas dans l'archive. Valeur publiée : L1(h) = 0,00396 m (table 3), en somme non pondérée sur les cellules (équation A3). Tolérance : écart relatif ≤ 15 % sur L1(h), et taux observé entre 1000 et 10 000 cellules dans 0,76 ± 0,10. Motif : le nombre de CFL, les conditions aux bords et l'instant exact de sortie ne sont pas écrits ; sur un schéma d'ordre 1, ils déplacent L1 de quelques pour cent ; 15 % reste bien en dessous de l'écart entre deux maillages successifs (facteur 5,8 entre n = 1000 et n = 10 000), donc une erreur de configuration grossière sera vue.

Le témoin négatif du plan s'applique : la même chaîne de calcul d'erreur, appliquée à un champ volontairement décalé de 1 mm, doit échouer.

### Second choix, famille différente : TELEMAC-2D v9.1.2

Raisons : licence GPL v3 compatible avec une exécution locale ; schémas d'éléments finis (NERD, ERIA, caractéristiques) qui donnent l'indépendance de famille, et schéma volumes finis HLLC ordre 1 qui permet un recoupement avec notre flux ; dépôt qui fournit, pour Ritter, Stoker, Thacker, la bosse, le frottement et Malpasset, les fichiers d'entrée et un fichier de résultat de référence par schéma ; Malpasset avec mesures écrites en table, ce qui en fait le meilleur candidat pour le cas réel. Limites : maillage triangulaire, donc pas de comparaison à maillage strictement égal ; construction plus lourde ; erreurs analytiques publiées en figures seulement.

**Cas de qualification proposé.** Ritter, `examples/telemac2d/dambreak/t2d_ritter-hllc.cas` à l'étiquette v9.1.2, comparé au fichier publié `f2d_ritter-hllc.slf` du même dossier. Tolérance : sur la hauteur d'eau au dernier pas commun, max |H − H_ref| ≤ 1e-4 × max(H_ref), et même critère sur la vitesse. Motif : même version, même maillage, même schéma explicite ; seuls le compilateur et l'ordre des opérations flottantes changent, ce qui produit des écarts de l'ordre de 1e-10 à 1e-6 en relatif sur 2,5 s ; 1e-4 tolère la plateforme et détecte toute mauvaise configuration. Un second contrôle, de même forme, sur `t2d_ritter-nerd.cas` qualifie la branche éléments finis.

### Réserve : ANUGA 3.2.0

Si TELEMAC dépasse le budget de construction (repli à deux jours du plan), ANUGA est le plus simple à installer et couvre le plus de nos contrôles (lac au repos avec île escarpée, MacDonald, transcritiques, Stoker, Ritter). Version 3.2.0 de préférence, antérieure à l'introduction de `CLAUDE.md`. Qualification possible seulement sur l'affirmation écrite des auteurs pour `lake_at_rest_steep_island` (« exact to numerical precision ») : max |w − 4,5| ≤ 1e-10 m et quantités de mouvement ≤ 1e-10 m²/s. C'est un critère faible, qui ne qualifie pas la dynamique ; il faudrait le dire en clair sur les cas concernés.

### Écartés

FullSWOF_2D (sources officielles inaccessibles ce jour), Basilisk (pas de version figée publiée), TRITON (même lignée que SERGHEI, pas de chiffres écrits vérifiés), GeoClaw (un seul de nos contrôles), LISFLOOD-FP (non instruit au-delà de la notice), Iber (pas ouvert).

## 4. Adresses ouvertes

- `https://gitlab.com/serghei-model/serghei` (LICENSE, README, étiquettes), `https://gitlab.com/serghei-model/serghei_testcases` (arbres actuel et au commit `3e009188`), `https://zenodo.org/api/records/7041392`, `.../8159947/versions`
- `https://gmd.copernicus.org/articles/16/977/2023/` et son PDF
- `https://gitlab.pam-retd.fr/otm/telemac-mascaret` (LICENSE.txt, étiquettes, `examples/telemac2d/{dambreak,thacker,bump,malpasset,friction}` à v9.1.2)
- `https://github.com/anuga-community/anuga_core` (LICENSE.txt, README.rst, `docs/source/background.rst`, `docs/source/mathematical_background.rst`, `docker/README.md`, `validation_tests/` à 4.2.0), `https://pypi.org/pypi/anuga/json`
- `https://github.com/clawpack/geoclaw` (LICENSE, README, `examples/tsunami/bowl-slosh/README.rst`), `https://pypi.org/pypi/clawpack/json`, `https://www.clawpack.org/geoclaw.html`, `http://depts.washington.edu/clawpack/geoclaw`
- `https://github.com/triton-hydro/triton` (LICENSE, README, `doc/introduction.rst`, `doc/papers.rst`)
- `https://arxiv.org/abs/1401.4125` et son PDF v3 ; `https://www.idpoisson.fr/fullswof/`, `https://www.idpoisson.fr/swashes/`, `https://sourcesup.renater.fr/projects/fullswof-2d/` (indisponibles le 29/12/2026)
- `http://basilisk.fr/src/COPYING`, `/src/INSTALL`, `/src/saint-venant.h`
- `https://zenodo.org/api/records/13121119` (LISFLOOD-FP 8.3)
- `https://pypi.org/pypi/swashes/json`, `https://github.com/conda-forge/swashes-feedstock` (`recipe/meta.yaml`)
