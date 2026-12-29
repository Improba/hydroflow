# État de l'art : couplage multi-échelle et multi-modèle en hydraulique à surface libre

| Élément | Valeur |
|---|---|
| Date du relevé | 29 décembre 2026 |
| Méthode | Recherche et lecture du web par un agent, sans accès aux bases bibliographiques payantes ; requêtes en anglais sur un moteur généraliste |
| Portée | Faits relevés, avec leur statut ; ce fichier ne porte aucun jugement de nouveauté |
| Références | Les clés bibliographiques correspondantes sont dans `docs/science/bibliography.md`, partie 1.7 |

L'absence de résultat n'est pas une preuve d'absence : plusieurs dépôts étaient bloqués et seules des sources ouvertes ont été lues.

## Statuts

Chaque fait porte un statut :

- **source consultée** : la page citée a été ouverte et lue pendant le relevé (en général le résumé, la page produit ou la documentation ; le texte intégral seulement quand c'est dit).
- **relevé indirect** : le fait vient d'un extrait de moteur de recherche, d'une notice bibliographique ou d'une source secondaire ; la source primaire n'a pas pu être ouverte (accès refusé, protection anti-robot, page introuvable) ou n'a pas été ouverte faute de temps.
- **non vérifié** : connaissance antérieure au relevé, non confirmée par une source ouverte. Ce statut correspond à « hypothèse » au sens de `docs/science/bibliography.md`.

## Limites d'accès

Le dépôt mediaTUM de l'université technique de Munich, theses.hal.science, portal.fis.tum.de et PubMed Central renvoient une page anti-robot ; ascelibrary.com, esaim-m2an.org et core.ac.uk renvoient une erreur 403 ; l'adresse sedhyd.org/2023Program/1/285.pdf renvoie une erreur 404 au jour du relevé. Les faits qui en dépendent sont donc au mieux en « relevé indirect ».

## Les briques de l'approche HydroFlow

Le relevé confronte la littérature à six briques de l'approche décrite dans `docs/PRODUCT.md` (sections 1.5, 4.2 à 4.4 et 5) :

1. **2D uniforme sur carte graphique** : Saint-Venant 2D sur grille uniforme, à l'échelle d'une vallée, calculé sur carte graphique.
2. **Zoom local emboîté** : une zone 2D au moins quatre fois plus fine, alimentée par le calcul d'ensemble, avec un bilan chiffré du transfert.
3. **Bief 1D emboîté** : un bief 1D et une zone 2D emboîtés dans un seul sens, avec un contrôle de validité de l'interface.
4. **Modèles locaux alimentés par le 2D** : un modèle local non hydrostatique en couches, puis un essai borné de CFD 3D, alimentés dans un seul sens.
5. **Ce que le produit écarte** : le couplage à double sens et le choix automatique du niveau de modèle.
6. **Provenance et rejeu** : provenance et preuves attachées à chaque résultat, rejeu par interface, ligne de commande, API ou agent IA.

---

## 1. Produits industriels

### FLOW-3D HYDRO (Flow Science, commercial)

- **Couplage** : 2D Saint-Venant et 3D RANS dans une même simulation, par blocs de maillage. Chaque bloc est désigné « shallow water » ou « 3D ». Le bloc Saint-Venant fournit les conditions de bord au bloc 3D, et la page indique que le bloc 3D renvoie des informations mises à jour au bloc Saint-Venant : **double sens**. Deux configurations : blocs adjacents, ou bloc 3D entièrement inclus dans un bloc Saint-Venant (emboîté). Source consultée : https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/
- **Validation publiée par l'éditeur** : un cas de tsunami sur plateau côtier reproduisant un essai de laboratoire de référence de la NOAA ; accord jugé « très bon » sur les hauteurs maximales de jet de rive et les temps d'arrivée, sans erreur chiffrée sur la page. Source consultée (même page).
- **Historique** : le modèle hybride serait apparu avec la version 10.1 (2012-2013) ; les blocs Saint-Venant comportent deux mailles verticales. Relevé indirect (forum CFD Online, note de version Digital Engineering 24/7, chapitre Taylor & Francis) : https://www.cfd-online.com/Forums/flow-3d/107071-hybrid-shallow-water-3d-flow-model.html
- **Étude comparative tierce** : Jazayei, Pilechi, Mohammadian (2024), « Comparative analysis of fully 3D and hybrid 2D/3D simulations in Flow-3D: a case study of Springbank Off-Stream Reservoir, Canada », Canadian Dam Safety Conference. Le résumé compare hybride et 3D complet sur des scénarios testés en laboratoire, sans chiffres d'écart ni de gain. Source consultée : https://nrc-publications.canada.ca/eng/view/object/?id=bd4cbb29-268d-409c-bc36-3fdb9ac09341
- **Barrage de Garrison (SEDHYD 2023)** : la présentation de Brian Fox (Flow Science), « 3D CFD modeling with FLOW-3D HYDRO », présente le cas de l'évacuateur de Garrison et cite parmi les capacités les « domaines combinés 2D/3D ». Relevé indirect (extraits de moteur ; le PDF sedhyd.org/2023Program/1/285.pdf et la page s285.html renvoient 404). **Aucune source consultée ne confirme que le cas de Garrison lui-même a été calculé en hybride** : le projet de l'université d'État du Colorado sur Garrison est décrit comme un modèle CFD 3D comparé au modèle 2D du corps des ingénieurs de l'armée américaine. Relevé indirect : https://hydraulicslab.engr.colostate.edu/numerical-model-for-garrison (certificat du site invalide, non ouvert).

### TELEMAC-MASCARET (consortium openTELEMAC, libre)

- **TELEMAC-2D et TELEMAC-3D** partagent le même maillage horizontal non structuré ; TELEMAC-3D résout les équations de Navier-Stokes (hydrostatique ou non hydrostatique selon l'option). Relevé indirect (Wikipédia, plaquette EDF).
- **Couplage 2D-3D** : un article de conférence sur l'estuaire de l'Escaut décrit un couplage **double sens** par méthode de Schwarz multiplicative (TELEMAC-2D avance un ou plusieurs sous-pas, puis TELEMAC-3D), via l'API TELEMAC, limité à un modèle 2D et un modèle 3D partageant le même pas de temps ; travail présenté comme préliminaire. Relevé indirect (PDF core.ac.uk/download/477676405.pdf, erreur 403).
- **MASCARET-TELEMAC (1D-2D)** : Barthélémy et al. (2014) décrivent un recouvrement où le 1D fournit les conditions de bord d'une zone 2D limitée, et où, en crue, un terme source renvoie au 1D les apports latéraux du 2D : couplage double sens activé en crue. Relevé indirect. L'API Python (TelApy) est présentée comme destinée notamment au « couplage multi-dimensionnel ». Relevé indirect : https://arxiv.org/abs/2012.09112
- **TELEMAC-3D et MASCARET** couplés par OpenPALM (3D-1D). Relevé indirect.
- **Validation** : un dossier de validation est livré avec le logiciel ; les cas tests sont rejoués à chaque version. Relevé indirect (manuel TELEMAC-2D, Wikipédia). Aucune source consultée sur un rejeu par l'utilisateur en une commande.

### MIKE (DHI, commercial)

- **MIKE FLOOD** : couplage 1D (MIKE 11, MIKE+, MOUSE) et 2D (MIKE 21) par liens « standard » (extrémité de bief vers mailles 2D), « latéraux » (chaîne de mailles le long d'un bief, débit par loi d'ouvrage), « side structure » (explicite, pour brèches et pompage). Relevé indirect (documentation MIKE OPERATIONS 2026, page renvoyant 404 à l'ouverture ; extraits de moteur).
- **MIKE 21 et MIKE 3 emboîtés en 2D-3D** : aucune source trouvée.

### Delft3D FM et D-HYDRO (Deltares, libre pour le moteur)

- D-Flow FM combine grilles curvilignes, mailles non structurées et réseaux 1D dans un même maillage ; Deltares écrit que cela facilite le couplage entre régions 1D, 2D et 3D. Relevé indirect (présentations Deltares, dépôt TU Delft, glossaire HYDROLIB).
- **3D sur une partie seulement du domaine** : aucune source trouvée qui le confirme ou l'infirme.

### HEC-RAS (corps des ingénieurs de l'armée américaine, gratuit, non libre)

- 1D et 2D couplés par ouvrages latéraux, connexions zone de stockage et zone 2D, et connexions directes. Relevé indirect (base de connaissances CivilGEO).
- **Carte graphique** : HEC-RAS 6.6 ne calcule pas sur carte graphique ; la version « RAS 2025 » introduit un solveur explicite présenté comme plus facile à porter sur carte graphique, et un document de questions-réponses du HEC annonce une exigence de carte NVIDIA récente « une fois le solveur GPU implémenté ». Relevé indirect (présentation CWEMF 2024, billet Substack, rapport QA). Aucune source consultée sur une version GPU livrée.

### TUFLOW (BMT, commercial)

- **TUFLOW HPC** calcule sur processeur ou carte graphique ; 1D ESTRY lié dynamiquement au 2D ; sous-maille (« Sub-Grid Sampling ») ; quadtree. Relevé indirect (manuel 2025-2026, extraits).
- **Domaines 2D de tailles différentes** : TUFLOW Classic permet de combiner « un nombre quelconque de domaines 2D de tailles et d'orientations différentes », liés par des nœuds 1D cachés ; TUFLOW HPC n'accepte qu'un domaine 2D et fait varier la taille par quadtree, qui « a remplacé » les domaines multiples comme approche recommandée ; la page signale une perte de précision des domaines multiples en écoulement complexe. La page ne dit pas si le lien est à sens unique ou double et ne décrit pas de bilan de masse propre au lien. Source consultée : https://docs.tuflow.com/classic-hpc/manual/2026.0/TwoD2DLinking-2.html
- Quadtree : cellules de même orientation, rapport 2 entre voisines. Relevé indirect.

### InfoWorks ICM (Autodesk, commercial)

- Moteur 2D parallèle sur carte graphique NVIDIA ; seul le 2D est accéléré ; toutes les fonctions ne sont pas prises en charge sur carte graphique ; gains annoncés « 12 fois ou plus » sur grands modèles. Relevé indirect (aide Autodesk 2024, blog Autodesk 2022).

### Iber, BASEMENT

- **Iber** : R-Iber, version carte graphique en CUDA Fortran du module Saint-Venant 2D d'Iber, gains d'un à deux ordres de grandeur annoncés. Relevé indirect. Couplage 1D (processeur) et 2D (carte graphique) hybride publié par Echeverribar, Morales-Hernández, Brufau, García-Navarro (2020, J. Hydroinformatics), sans lien établi avec le produit Iber. Relevé indirect : https://zaguan.unizar.es/record/106750
- **BASEMENT** (ETH Zurich) : aucune source trouvée sur un couplage 1D-2D ou une version carte graphique pendant ce relevé.

### OpenFOAM (travaux de couplage)

Voir la section 2 (shallowInterFoam, shallowInterFoamOL, couplage par preCICE).

### ANSYS Fluent, STAR-CCM+

Aucune source trouvée sur un couplage natif avec Saint-Venant 2D pendant ce relevé (requête non approfondie).

---

## 2. Recherche 2D-3D

### Mintgen et Manhart 2018, université technique de Munich

- **Référence** : F. Mintgen, M. Manhart, « A bi-directional coupling of 2D shallow water and 3D Reynolds-averaged Navier–Stokes models », J. Hydraul. Res. 56(6), 771-785, 2018, DOI 10.1080/00221686.2017.1419989. Source consultée (résumé IAHR) : http://www.iahr.org/library/infor?pid=4079
- **Couplage** : Saint-Venant 2D et RANS 3D, **double sens**, échange de variables aux interfaces, parallélisé. Validation par comparaison à des calculs purs Saint-Venant et purs RANS ; les ondes traversent l'interface sans distorsion notable ; cas d'une onde de crue heurtant un obstacle. Source consultée (même résumé).
- **Méthode** : conditions de Dirichlet-Neumann combinées selon le régime à l'interface (version de conférence 2014) ; code libre dans OpenFOAM (solveur shallowInterFoam, combinant shallowFoam et interFoam). Relevé indirect.
- **Thèse de Mintgen** : « Coupling of Shallow and Non-Shallow Flow Solvers – An Open Source Framework », TUM 2018, mediaTUM 1369622. Relevé indirect.

### Deux documents du dépôt mediaTUM

- **mediaTUM 1546649** : thèse de doctorat TUM (soutenance acceptée le 4 novembre 2020, premier rapporteur M. Manhart), titre relevé « An Open Source 2D-3D Coupled Model for flood simulations », attribuée par les extraits à Hao Zeng. Modèle couplé **shallowInterFoamOL**, fusion de shallowFoam et interFoam dans OpenFOAM, avec un algorithme à **recouvrement** maille à maille. Relevé indirect (page anti-robot).
- Motivation du recouvrement (article IAHR 2019) : avec le couplage Dirichlet-Neumann d'origine, un ressaut remontant en régime torrentiel ne peut pas traverser l'interface 2D-3D ; le recouvrement autorise une condition de Dirichlet à l'aval même en torrentiel ; preuve de concept sur un ressaut remontant. Relevé indirect.
- **mediaTUM 1577072** : mémoire de master (et non thèse), F. J. Espinosa Pelaez, « A flexible approach to 2D-3D coupling of a Shallow-Water Equation solver to OpenFOAM ». Solveur Saint-Venant C++ du SCCS couplé à interFoam par la bibliothèque preCICE ; cas de rupture de barrage et de canal ; erreurs dépendantes du sens de couplage et du régime fluvial ou torrentiel. Relevé indirect.

### Choudhary et al., J. Hydraul. Eng. (DOI 10.1061/JHEND8.HYENG-13631)

- Couplage **monolithique (fort)** à l'interface entre modèles **2D et 3D de Saint-Venant** (3D hydrostatique en eaux peu profondes, et transport), dans le cadre AdH (Adaptive Hydraulics) ; conservation de la masse et de la quantité de mouvement à l'interface ; méthode dite conservative, stable, convergente, moins coûteuse que le 3D complet ; comparée à des calculs tout 2D et tout 3D. Relevé indirect (page ASCE en erreur 403 ; extrait et présentation d'un groupe de l'Oden Institute). **Le volume 151(1) et l'année 2025 n'ont pas pu être confirmés.** Il s'agit d'un 3D hydrostatique, pas de Navier-Stokes ni de CFD à surface libre.

### Miglio, Perotto, Saleri 2005

- « Model coupling techniques for free-surface flow problems », parties I et II, et chapitre « A multiphysics strategy for free surface flows » (Domain Decomposition Methods, 2005) : couplage de modèles 1D et 2D hydrostatiques (partie I, choix a priori de la zone de chaque modèle) et hiérarchie de modèles 2D de type Saint-Venant (partie II, couplage hétérogène en physique). Relevé indirect (notices Politecnico di Milano, Springer). Aucune source consultée ne montre un couplage avec Navier-Stokes 3D dans ces travaux.

### Couplages SPH et Saint-Venant

- Couplage 1D-2D de modèles SPH Saint-Venant par zone tampon (Adv. Water Resour. 2018) ; les auteurs écrivent qu'aucune étude de couplage SPH et Saint-Venant n'existait avant. Relevé indirect.
- Modèle SPH hybride Navier-Stokes et Boussinesq à double sens (J. Hydrol. 2024), échange par frontière ouverte. Relevé indirect.
- Couplage différences finies Saint-Venant et SPH Navier-Stokes 2D pour la houle (ISCS 2015). Relevé indirect.
- Aucune source trouvée sur un couplage SPH 3D alimenté à sens unique par un calcul d'inondation 2D.

### Saint-Venant vers VOF pour évacuateurs

- Hormis FLOW-3D HYDRO et la lignée shallowInterFoam (ressaut remontant), aucune publication 2023-2026 trouvée sur un couplage 2D Saint-Venant vers 3D VOF à sens unique appliqué à un évacuateur.
- Travaux plus anciens relevés : « Coupling of 2DH-3D hydrodynamic numerical models for simulating flow around river hydraulic structures » (Saint-Venant 2D et RANS 3D à surface libre, piles de pont et épis) ; thèse Cardiff 2012 « Integrated 2D-3D free surface hydro-environmental modelling » (échange itératif à chaque pas). Relevé indirect.

### Travaux 2023-2026 relevés

- Springbank (FLOW-3D, 2024), ci-dessus. Source consultée.
- Choudhary et al. (J. Hydraul. Eng.), ci-dessus. Relevé indirect.
- Aucune autre publication 2023-2026 de couplage 2D Saint-Venant et 3D Navier-Stokes pour l'hydraulique fluviale trouvée avec les requêtes essayées.

---

## 3. Recherche 1D-2D

| Travail | Couplage | Sens | Méthode | Validation | Statut |
|---|---|---|---|---|---|
| Fernández-Nieto, Marin, Monnier, Computers & Fluids 39(6), 2010 | 1D global et 2D local **superposés** | double (termes sources dans le 1D) | volumes finis indépendants (Roe, HLL, Rusanov), terme de couplage rendant le schéma global bien équilibré | cas numériques | relevé indirect (HAL hal-00908275) |
| Bladé, Gómez-Valentín, Dolz et al., Adv. Water Resour. 42, 17-29, 2012 | 1D lit mineur, 2D lit majeur | double | couplage entièrement conservatif par les flux numériques, échange de quantité de mouvement | non relevé | relevé indirect |
| Morales-Hernández, García-Navarro, Burguete, Brufau, Computers & Fluids 81, 26-44, 2013 | 1D sections en travers, 2D triangles | double | volumes finis décentrés conservatifs, couplage adapté au régime | configurations académiques ; suite appliquée au Tibre (Appl. Math. Model. 40(3), 2016) | relevé indirect |
| Nwaigwe, Dedner, arXiv:1701.02577, 2017, « Horizontal Coupling Method » | 1D chenal, 2D plaine | double (déduit du texte) | volumes finis, reconstruction hydrostatique, deux débits latéraux par section, schéma bien équilibré et sans « inondation numérique » | trois cas numériques | source consultée : https://arxiv.org/abs/1701.02577 |
| Echeverribar et al., J. Hydroinformatics 2020 | 1D processeur, 2D carte graphique | double | pas de temps partagé à surveiller | cas réels de crue | relevé indirect |

- Un article compagnon, « A two-layer approach for coupling 1D/2D shallow water flow models » (arXiv:1701.04476), est apparu dans les résultats ; non ouvert.
- **Contrôle de validité de l'interface à sens unique** : aucune publication trouvée qui fasse du 1D vers 2D à sens unique un objet d'étude avec un contrôle publié de la validité de l'interface. Les travaux relevés sont tous à double sens.

---

## 4. Multi-résolution et emboîtement 2D

### GeoClaw (Clawpack, libre BSD : licence non vérifiée dans ce relevé)

- AMR par blocs, sèches et mouillées traitées automatiquement, tsunamis et ruptures de barrage. Relevé indirect (arXiv:1008.0455).
- Version carte graphique (Qin, LeVeque, Motley 2019) : 3,6 à 6,4 fois plus rapide sur une carte graphique que sur 16 cœurs ; validation sur le tsunami de 2011 et un séisme hypothétique de la faille de Seattle. Relevé indirect : https://arxiv.org/abs/1901.06798
- Le raffinement est **à double sens par construction** (grilles fines et grossières mises à jour ensemble). Non vérifié dans une source consultée.

### Basilisk et Gerris (S. Popinet, libre GPL : licence non vérifiée dans ce relevé)

- « Quadtree-adaptive tsunami modelling » (Ocean Dynamics 2011) : schéma d'Audusse bien équilibré et positif étendu au quadtree adaptatif, validé sur un bassin parabolique analytique, le cas de Monai, puis l'océan Indien 2004 ; implémenté dans Gerris. Relevé indirect. Application au Tohoku 2011 avec résolution adaptée de 250 m à 250 km (NHESS 2012). Relevé indirect.
- Basilisk, successeur, sert aussi à Saint-Venant et Green-Naghdi adaptatifs. Relevé indirect.

### LISFLOOD-FP (université de Sheffield et de Bristol, libre GPL v3)

- Version 8.0 (Shaw et al., GMD 14, 3577-3602, 2021) : solveurs DG2 et FV1 sur processeurs multicœurs et cartes graphiques NVIDIA. Relevé indirect.
- Version 8.1 : adaptativité **statique** par (multi)ondelettes. Relevé indirect.
- Version 8.2 (Chowdhury et Kesserwani, GMD 18, 9827-9854, 2025) : adaptativité **dynamique** MWDG2 sur carte graphique, raffinement dyadique depuis une maille, seuil d'erreur unique ε, adaptation à chaque pas de temps global ; plus grande grille uniforme de départ 4096 × 4096 (environ 16,8 millions de mailles) sur A100 80 Go, L ≥ 13 infaisable ; accélérations de 1,2 à 4,5 selon les cas ; validation sur quatre cas de tsunami avec mesures (Monai, Seaside Oregon, Tauranga, Hilo) ; licence GPL v3. L'article ne parle ni d'emboîtement ni de couplage à sens unique : c'est une grille adaptative unique. Source consultée : https://gmd.copernicus.org/articles/18/9827/2025/

### Modèles de tsunami à grilles emboîtées

- **COMCOT** : hiérarchie de grilles emboîtées, jusqu'à 12 sous-grilles par niveau, pas uniforme par région. Relevé indirect (copie Scribd du manuel v1.7). **PCOMCOT** (version parallèle, avec modèle non hydrostatique moyenné) annonce un emboîtement à sens unique et à double sens. Relevé indirect (résumé JpGU 2023).
- **FUNWAVE-TVD** (Choi, Shi, Malej, Smith, Kirby, Grilli, GMD 15, 5441-5459, 2022) : interface d'emboîtement **double sens** par blocs ; les auteurs écrivent que les chaînes à sens unique antérieures demandaient beaucoup de post-traitement et pouvaient créer des incohérences par réflexion aux bords. Aucune erreur de masse ou de volume chiffrée au transfert : la conservation est argumentée par construction (formes conservatives, interpolation linéaire, moyenne linéaire pour la restriction). Défauts qualitatifs signalés (amortissement côté grossier, diffraction parasite près des bords d'emboîtement). Validation : bosse rectangulaire (cohérence interne), shoal de Berkhoff (laboratoire, coût 46,5 % du calcul fin unique), jet de rive autour d'une île (laboratoire), Crescent City 2011 (mesures de marégraphe). Source consultée : https://gmd.copernicus.org/articles/15/5441/2022/
- **MOST** (NOAA) : trois grilles emboîtées, non vérifié dans une source consultée.

### Emboîtement pour l'inondation

- **MSN_Flood** (Comer, Olbert, Nash, Hartnett, NHESS 17, 205-224, 2017) : cascade de quatre modèles liés dynamiquement à 90 m, 30 m, 6 m et 2 m sur Cork ; frontière emboîtée par mailles fantômes et interpolation adaptative suivant le découvrement. Le résumé ne dit pas si le sens est unique ou double et ne chiffre pas la perte de masse au transfert. Source consultée : https://nhess.copernicus.org/articles/17/205/2017/
- D'après un extrait du texte intégral, les « erreurs de bord » d'emboîtement viennent surtout des pertes de masse et de quantité de mouvement des schémas de bord non conservatifs et d'un mauvais placement des frontières ; la formulation par mailles fantômes les réduit nettement. Relevé indirect.
- **TUFLOW Classic, domaines multiples** : voir la section 1 (lien par nœuds 1D cachés, supplanté par le quadtree). Source consultée.
- Thèse « New nested grids technique for 2D shallow water equations » (université Côte d'Azur, 2018, tel-02271260). Relevé indirect, contenu non lu (page anti-robot).
- Shamkhalchian et de Almeida (J. Hydraul. Res. 2019 et suite) : mise à l'échelle de Saint-Venant sur deux maillages emboîtés. Relevé indirect.

### HiPIMS, SERGHEI, TRITON (grilles uniformes, plusieurs cartes graphiques)

- Voir la section 8. Aucune source trouvée sur un emboîtement à sens unique avec bilan de transfert dans ces trois codes.

### Qui publie un emboîtement à sens unique avec bilan de transfert ?

Aucune source trouvée qui publie, pour un modèle d'inondation 2D, un emboîtement à sens unique **accompagné d'un bilan chiffré du transfert** (volume entrant par la frontière comparé au volume sortant du calcul d'ensemble, ou erreur de masse à l'interface). Les sources consultées sur l'emboîtement (FUNWAVE-TVD, MSN_Flood, TUFLOW) soit sont à double sens, soit ne chiffrent pas le transfert dans la partie lue. L'absence de résultat n'est pas une preuve d'absence.

---

## 5. Hydrostatique vers non hydrostatique dans un même cadre

- **SWASH** (Zijlema, Stelling, Smit, Coastal Engineering 2011, TU Delft) : Saint-Venant non linéaire étendu à la pression non hydrostatique, multicouche, 1D et 2D horizontal ; libre (SourceForge). Relevé indirect : https://swash.sourceforge.io/
- **NHWAVE** (Ma, Shi, Kirby, Ocean Modelling 2012) : Navier-Stokes incompressible en coordonnées sigma, schéma de Godunov, déferlement et tsunamis de glissement. Licence non vérifiée. Relevé indirect.
- **Basilisk multicouche** (Popinet, J. Comput. Phys. 418:109609, 2020) : modules empilables du Saint-Venant hydrostatique jusqu'à l'extension non hydrostatique (quantité de mouvement verticale et pression non hydrostatique) ; codes sources fournis pour reproduire tous les résultats de l'article. La page du module ne mentionne ni quadtree ni carte graphique. Source consultée : https://basilisk.fr/src/layered/README
- **Modèles moyennés à moments verticaux (VAM)** : Escalante-Sánchez, Morales-de-Luna, Cantero-Chinchilla, Castro-Orgaz (J. Comput. Phys. 504:112882, 2024), coût comparable à Serre-Green-Naghdi ; application aux ruptures de barrage par Cantero-Chinchilla, Bergillos, Gamero, Castro-Orgaz, Cea, Hager (Water 2020), accord jugé acceptable avec l'expérience. Relevé indirect. **Le nom « VAMONOS » n'a pas été trouvé** ; la famille VAM est la plus proche.
- **Couplage Serre-Green-Naghdi et Saint-Venant** : opérateurs d'interface asymptotiques (Galaz, Kazolea, Rousseau, linéaire) ; couplage à interface épaisse avec indicateur de zone et conservation de l'énergie mécanique (ESAIM: M2AN 2024) ; thèse de l'université de Mons 2024 avec erreur de couplage. Relevé indirect.
- **Commutation locale** : Firdaus et Behrens, « Two-Dimensional Locally Adaptive Non-Hydrostatic Extension of Shallow Water Equations », arXiv:2606.27562, juin 2026 : correction non hydrostatique appliquée seulement là où elle compte, selon deux indicateurs (rapport hauteur totale sur élévation de surface, norme de vitesse horizontale), environ 40 % de coût en moins sans perte de précision sur des cas de type tsunami ; validation sur houle au-dessus d'un shoal semi-circulaire et propagation de tsunami ; pas de lien vers un code. Source consultée : https://arxiv.org/abs/2606.27562
- **PCOMCOT** : Saint-Venant et modèle non hydrostatique moyenné dans un même code. Relevé indirect.
- **Alimentation d'un modèle non hydrostatique en couches par un calcul 2D d'inondation à sens unique** : aucune source trouvée.

---

## 6. Choix adaptatif du modèle (« model adaptivity »)

- **Perotto 2006** : « Adaptive modeling for free-surface flows », ESAIM: M2AN 40(3), 469-499. Estimateur a posteriori d'erreur de modèle orienté but (dual), étendu de Braack et Ern (2003) aux problèmes instationnaires ; l'outil identifie **automatiquement** les zones où le modèle grossier peut remplacer le modèle fin sous une tolérance sur une fonctionnelle choisie. Source consultée : https://www.numdam.org/item/M2AN_2006__40_3_469_0. La hiérarchie (Boussinesq, Serre, Saint-Venant 2D, et équivalents 1D) est citée par un extrait. Relevé indirect.
- **Micheletti et Perotto** (rapport MOX 20/2008) : adaptation conjointe du modèle et du maillage, appliquée à Saint-Venant instationnaire. Relevé indirect.
- **Wallwork et al.** (SN Applied Sciences 2020) : estimation d'erreur orientée but pour Saint-Venant non linéaire et adaptation métrique de maillage (adaptation du maillage, pas du modèle). Relevé indirect.
- **Firdaus et Behrens 2026** (section 5) : activation locale par indicateurs physiques, sans estimateur d'erreur de modèle formel dans le résumé. Source consultée.
- **Indicateur de zone Green-Naghdi et Saint-Venant** (ESAIM: M2AN 2024). Relevé indirect.
- Constat factuel : la littérature trouvée est mathématique (estimateurs, cas académiques) ; aucune source trouvée d'un code d'inondation opérationnel qui choisisse le niveau de modèle par estimation d'erreur de modèle.

---

## 7. Chaîne de preuve, provenance et agents IA

### Deux prépublications récentes

- **Inunda** (arXiv:2607.09614, Zhi Li, 10 juillet 2026) : « A GPU-Native, Agent-enabled, Differentiable Solver for High-Resolution Flood Inundation Modeling ». Saint-Venant 2D par un **schéma d'inertie locale** conservatif, différentiable (PyTorch), calage par gradient. Plus grand cas chiffré : **1,2 million de mailles à 10 m** (sous-bassin de Brays Bayou, six jours de Harvey) résolu en 254 s sur A100 (82,5 s sur B200). Validation sur Harvey 2017 (erreur absolue moyenne 0,67 m sur laisses de crue), crue éclair du centre du Texas de juillet 2025, cicatrice d'incendie de Rio Ruidoso. Provenance : données d'entrée publiques, archives HydroShare, intégration identique sur toutes les cartes testées, sorties conformes CF, environnement logiciel déclaré ; les auteurs reconnaissent que la comparaison entre modèles n'est « pas entièrement contrôlée ». **Le texte HTML lu ne contient aucun passage sur agent, modèle de langage ou MCP** : le terme « agent-enabled » du titre n'est pas défini dans le texte lu. Licence du logiciel non indiquée ; site inunda.ai (page sans contenu lisible). Sources consultées : https://arxiv.org/abs/2607.09614 et https://arxiv.org/html/2607.09614
- Le même auteur (Zhi Li) cosigne **AQUAH** (arXiv:2508.02936, août 2025, atelier ICCV 2025) : agent fondé sur des modèles de langage à vision qui, à partir d'une demande en langage naturel, récupère terrain, forçages et stations, configure un modèle **hydrologique**, lance le calcul et produit un rapport PDF autonome ; les auteurs disent qu'il faut plus de calage et de validation avant un usage opérationnel. Source consultée : https://arxiv.org/abs/2508.02936. Le lien éventuel entre AQUAH et le « agent-enabled » d'Inunda n'est pas établi par une source.
- **DiffSWE2d** (arXiv:2609.11426, Zhonghou Xu, 10 septembre 2026) : solveur Saint-Venant différentiable libre en PyTorch pour inondation et tsunami, validé sur deux cas de référence, démonstration d'inversion de forme de tsunami ; code annoncé sur GitHub, licence du code non indiquée ; carte graphique et nombre de mailles non mentionnés dans le résumé. Source consultée : https://arxiv.org/abs/2609.11426

### Surfaces pour agents IA (MCP) autour de codes hydrauliques

- **Agentic HEC-RAS** (Zhonghao Zhang, université de Victoria, licence MIT, 2026, « expérimental, pré-version ») : serveur MCP et compétences pour Claude Code, Codex, Hermes, OpenClaw ; dix outils (modifier hydrogrammes et plans sur une copie, lancer HEC-RAS sans interface, tracer, comparer, extraire, **écrire un manifeste de provenance** sha256 qui recense projet, plan, entrées, résultats, figures avec empreintes, contrôle qualité du calcul, modifications et appels d'outils) ; vérifié de bout en bout sur l'exemple officiel Muncie 2D avec HEC-RAS 7.0.1 ; ne construit pas de modèle neuf ; exige Windows et HEC-RAS installé. Sources consultées : https://github.com/Zhonghao1995/Agentic-HEC-RAS et https://glama.ai/mcp/servers/be4q97n2d2
- **ras-commander-mcp** (CLB Engineering, licence MIT, versions 0.3.x en 2025, 0.4.0 en octobre 2026) : serveur MCP **en lecture seule** sur les fichiers texte de projets HEC-RAS ; ne lance pas de calcul. Source consultée : https://pypi.org/project/ras-commander-mcp/
- **Hydrata MCP Server** (licence MIT) : 80 outils pour construire, chiffrer, lancer et relire des modèles **ANUGA** sur le service en ligne Hydrata ; calcul dans le nuage, compte requis. Source consultée : https://glama.ai/mcp/servers/l18jgtu6fk
- **SWMM-MCP** et **Agentic SWMM** : serveurs MCP pour le modèle d'assainissement SWMM. Relevé indirect.
- **pyHMT2D** (Penn State) : objectif annoncé d'exposer SRH-2D et HEC-RAS par un serveur MCP. Relevé indirect.
- **Flood Modeller** : le point MCP déclaré dans son fichier llms.txt sert le contenu du site (outils Wix), pas le moteur de calcul. Source consultée : https://www.floodmodeller.com/llms.txt
- **HydroAgent** (arXiv:2605.17792, mai 2026) : agent entraîné par renforcement pour le calage d'un modèle hydrologique (CREST). Relevé indirect.
- Scénarios d'inondation générés en boucle par un modèle de langage avec SWMM et CA-ffé (NeurIPS 2026). Relevé indirect.
- Aucun serveur MCP trouvé pour TUFLOW, LISFLOOD-FP ou TELEMAC.

### Validation rejouable et dossier de calcul

- **ANUGA** : suite de validation lancée par `python run_auto_validation_tests.py` depuis `validation_tests/`, puis rapport PDF par algorithme par `validations_produce_results.py` (LaTeX requis) ; catégories analytiques, laboratoire (Okushiri), cas réels longs exclus du lancement standard. C'est en pratique une validation rejouable par l'utilisateur, en deux commandes. Source consultée : https://anuga.readthedocs.io/en/latest/reference/validation.html
- **WarpFlow v1.0** (Backhaus et Stamm, TU Dresden, prépublication GMD, 2026, AGPLv3) : paquet de tests et de reproductibilité archivé sur Zenodo (10.5281/zenodo.22276867), reproductibilité processeur et carte graphique, tests de régression entre versions, API de script et couche de greffons. Source consultée : https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/
- **Basilisk** (Popinet 2020) : sources fournies pour reproduire tous les résultats et figures de l'article. Relevé indirect.
- **LISFLOOD-FP 8.2** : fichiers de cas, données, tutoriel vidéo et documentation publics. Source consultée (article GMD).
- **TELEMAC** : dossier de validation livré, cas rejoués à chaque version par les développeurs. Relevé indirect.
- **SWASHES** : bibliothèque C++ de solutions analytiques de Saint-Venant pour tester un code. Relevé indirect : https://arxiv.org/abs/1110.0288
- Aucune source trouvée d'un code hydraulique qui associe dans un même produit : validation rejouée en une commande, dossier de calcul avec provenance attaché à chaque résultat, et surface MCP native du moteur. Les briques existent séparément (ANUGA pour la validation, Agentic HEC-RAS pour la provenance par manifeste et le MCP, mais sur un moteur tiers fermé).

---

## 8. Vitesse : dix millions de mailles et plus sur une carte graphique

| Code | Physique | Chiffre publié | Matériel | Statut |
|---|---|---|---|---|
| WarpFlow v1.0 (prépublication 2026) | Saint-Venant complet (advection gardée), grille décalée C, quantité de mouvement semi-implicite | Dresde à 2 m : environ **166 millions de mailles** (91 millions de mailles de terrain), événement de 2 h (pluie centennale d'une heure) en **14,4 min** ; 5 m en 51,7 s | une carte grand public (RTX 4080 16 Go selon les rapporteurs) | source consultée ; non encore relu par les pairs ; un rapporteur note l'absence de comparaison à des observations urbaines |
| LISFLOOD-FP 8.2 (2025) | Saint-Venant complet DG2 adaptatif | grille uniforme de départ jusqu'à 16,8 millions de mailles, accélérations de 1,2 à 4,5 grâce à l'adaptation | une A100 80 Go | source consultée ; temps absolus non relevés |
| SERGHEI-SWE (GMD 2023, BSD) | Saint-Venant complet, premier ordre | 552 millions de mailles en 95,4 s sur 128 cartes graphiques (rupture circulaire) ; Malpasset : A100 6,5 fois un nœud processeur complet | plusieurs cartes graphiques | source consultée ; pas de chiffre absolu sur une seule carte dans la partie lue |
| SERGHEI (SBAC-PAD 2025) | idem | mise à l'échelle forte jusqu'à 1024 cartes graphiques, efficacité supérieure à 90 % | Frontier, JUWELS, JEDI, Aurora | source consultée (résumé) |
| Inunda (2026) | **inertie locale** | 1,2 million de mailles, six jours en 254 s | une A100 | source consultée |
| RIM2D (GFZ Potsdam) | **inertie locale** | pas de nombre de mailles dans les résumés lus ; version 0.2 limitée à une carte graphique | CUDA Fortran | source consultée (résumé Frontiers 2024) et relevé indirect (NHESS 2024) |
| TRITON (ORNL, Environ. Model. Softw. 141, 2021, libre) | Saint-Venant 2D, premier ordre, frottement implicite local | « temps prometteurs » sans chiffre dans le résumé | une ou plusieurs cartes graphiques, Summit | source consultée (résumé OSTI) ; chiffres du texte intégral non relevés dans ce relevé (fichier trop volumineux) |
| HiPIMS (Loughborough, Newcastle) | Saint-Venant complet, Godunov | aucun nombre de mailles relevé ; étude nationale sur l'Angleterre en plusieurs cartes graphiques (EGU 2026) | plusieurs cartes graphiques | relevé indirect |
| Buttinger-Kreuzhuber et al. 2022 (Autriche, échelle régionale) | Saint-Venant (code de l'auteur, non confirmé) | tuile de 50 millions de mailles mouillées, trois jours simulés en moins de trois jours ; limite mémoire environ 150 millions | une Titan RTX | relevé indirect (PubMed Central bloqué) |
| TUFLOW HPC | Saint-Venant 2D | « jusqu'à 100 fois plus rapide que Classic » | carte graphique | relevé indirect (manuel) |
| InfoWorks ICM | Saint-Venant 2D | « 12 fois ou plus » | carte graphique NVIDIA | relevé indirect |
| HEC-RAS 6.6 | Saint-Venant 2D implicite ou onde diffusive | pas de calcul sur carte graphique ; solveur explicite de RAS 2025 conçu pour la porter | processeur | relevé indirect |

Les chiffres de TRITON, HiPIMS et LISFLOOD-FP 8.3 lus en texte intégral pour la décision de schéma sont dans `docs/science/bibliography.md`, partie 2.7.

---

## Liste 1 : ce qui existe déjà, avec la source la plus proche de chaque brique

- **Brique 1, 2D uniforme sur carte graphique à l'échelle d'une vallée** : nombreux codes. Le plus proche en taille sur une seule carte : WarpFlow v1.0 (166 millions de mailles à 2 m, 14,4 min pour 2 h simulées, carte grand public, AGPLv3), source consultée : https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/. Autres : SERGHEI (BSD), TRITON, LISFLOOD-FP 8.x (GPL v3), TUFLOW HPC, ICM.
- **Brique 2, zoom local plus fin, emboîté, alimenté par le calcul d'ensemble** : MSN_Flood (cascade 90, 30, 6 et 2 m, mailles fantômes, Cork), source consultée : https://nhess.copernicus.org/articles/17/205/2017/ ; FUNWAVE-TVD (emboîtement par blocs, double sens), source consultée : https://gmd.copernicus.org/articles/15/5441/2022/ ; TUFLOW Classic, domaines multiples, source consultée ; COMCOT et PCOMCOT (sens unique et double annoncés), relevé indirect. Raffinement adaptatif d'une grille unique : LISFLOOD-FP 8.2, GeoClaw, Basilisk.
- **Brique 3, bief 1D emboîté avec une zone 2D** : MIKE FLOOD, HEC-RAS, TUFLOW (ESTRY), MASCARET-TELEMAC, D-Flow FM (relevé indirect) ; littérature : Fernández-Nieto, Marin, Monnier 2010 (1D et 2D superposés), Bladé et al. 2012, Morales-Hernández et al. 2013, Nwaigwe et Dedner 2017 (source consultée : https://arxiv.org/abs/1701.02577). Tous les travaux relevés sont à double sens.
- **Brique 4, non hydrostatique en couches puis CFD 3D, alimentés par le 2D** : en couches dans un même cadre, Basilisk multicouche (source consultée : https://basilisk.fr/src/layered/README), SWASH, NHWAVE ; commutation locale, Firdaus et Behrens 2026 (source consultée). 2D vers 3D : FLOW-3D HYDRO hybride (double sens, source consultée), Mintgen et Manhart 2018 (double sens, source consultée), shallowInterFoamOL (recouvrement), couplage preCICE (mémoire TUM), Choudhary et al. (2D-3D hydrostatique, monolithique).
- **Brique 5, couplage double sens et choix automatique (écartés par le produit)** : le double sens est la règle dans les sources relevées (FLOW-3D, Mintgen et Manhart, FUNWAVE-TVD, TELEMAC 2D-3D, 1D-2D). Le choix automatique de modèle par estimation d'erreur est publié en mathématiques appliquées : Perotto 2006 (source consultée : https://www.numdam.org/item/M2AN_2006__40_3_469_0), Micheletti et Perotto 2008 ; activation locale par indicateurs : Firdaus et Behrens 2026.
- **Brique 6, provenance, preuves, rejeu, agents** : validation rejouable par l'utilisateur, ANUGA (source consultée) ; paquet de reproductibilité archivé, WarpFlow (source consultée) ; manifeste de provenance par empreintes et serveur MCP, Agentic HEC-RAS (source consultée, moteur tiers, pré-version) ; MCP pour ANUGA en nuage, Hydrata (source consultée) ; agent de bout en bout avec rapport PDF pour l'hydrologie, AQUAH (source consultée).

## Liste 2 : ce pour quoi aucune source n'a été trouvée après recherche

L'absence de résultat n'est pas une preuve d'absence : les requêtes ci-dessous, en anglais, ont été lancées sur un moteur généraliste, sans accès aux bases bibliographiques payantes, et plusieurs dépôts étaient bloqués.

1. **Emboîtement 2D-2D à sens unique pour l'inondation avec bilan chiffré du transfert publié.** Requêtes : « one-way nested grid flood inundation model mass conservation interface error assessment shallow water » ; « "one-way" nesting coarse fine shallow water flood model boundary conditions transferred "volume" error river urban fine resolution downscaling hydrodynamic » (recherche étendue) ; « COMCOT nested grid one-way two-way coupling tsunami model » ; « TUFLOW multiple 2D domains 2D/2D link different cell size nested domain ».
2. **Bief 1D vers zone 2D à sens unique avec contrôle publié de validité de l'interface.** Requêtes : celles de la section 3 (« Morales-Hernández 2013 conservative 1D-2D… », « Fernández-Nieto Marin Monnier 2010… », « Bladé… 2012… ») ; aucun des travaux trouvés n'est à sens unique.
3. **Modèle non hydrostatique en couches alimenté à sens unique par un calcul 2D d'inondation.** Requêtes : « Popinet 2020 vertically-Lagrangian non-hydrostatic multilayer solver Basilisk… », « coupling Serre Green-Naghdi and nonlinear shallow water domain decomposition interface switching breaking », « SWASH non-hydrostatic wave-flow model layers… NHWAVE… ».
4. **Couplage 2D Saint-Venant vers 3D VOF à sens unique pour un évacuateur, publié en 2023-2026.** Requêtes : « coupled 2D shallow water 3D VOF spillway OpenFOAM one-way boundary condition 2023 2024 2025 » ; « 2D-3D hybrid hydrodynamic model river shallow water coupled 3D Navier-Stokes preCICE 2024 2025 2026 hydraulic structure » (recherche étendue).
5. **Confirmation que l'étude FLOW-3D du barrage de Garrison (SEDHYD 2023) utilise le modèle hybride.** Requête : « FLOW-3D HYDRO Garrison Dam spillway hybrid shallow water 3D SEDHYD 2023 » ; PDF en 404.
6. **Le nom « VAMONOS ».** Requête : « VAMONOS depth-averaged non-hydrostatic vertical moments Cea Fernández-Nieto shallow water » ; seule la famille VAM a été trouvée.
7. **Un code d'inondation opérationnel qui choisit le niveau de modèle par estimation d'erreur de modèle.** Requête : « model adaptivity a posteriori modeling error estimation shallow water hierarchical models goal-oriented ».
8. **Une seule chaîne réunissant 2D, zoom, 1D et modèle local dans un même fichier d'étude, à sens unique, avec bilans de transfert.** Pas de requête dédiée concluante ; aucune des sources lues ne décrit cet assemblage.
9. **Un code hydraulique avec surface MCP native du moteur (non par enveloppe d'un logiciel tiers) et validation rejouable en une commande.** Requêtes : « LLM agent hydraulic modelling HEC-RAS MCP server » ; « agentic flood simulation large language model autonomous hydrodynamic model setup 2025 2026 arXiv » ; « MCP server flood model TUFLOW OR LISFLOOD OR TELEMAC OR "shallow water" agent tools » ; « hydraulic model validation suite reproducible "one command" benchmark shallow water verification report open source ».
10. **La signification de « agent-enabled » dans Inunda.** Lecture du résumé et du texte HTML d'arXiv:2607.09614 et de la page inunda.ai : aucun passage sur agent, modèle de langage ou MCP.
11. **Faits non confirmés faute d'accès** : volume 151(1) et année 2025 de Choudhary et al. ; contenu des thèses mediaTUM 1546649 et 1577072 (relevé seulement par extraits) ; chiffres sur une seule carte graphique de TRITON et HiPIMS ; partition 2D et 3D dans un même maillage D-Flow FM ; couplage 1D-2D et carte graphique dans BASEMENT ; couplages natifs ANSYS ou STAR-CCM+ avec Saint-Venant.

Vérification : relevé fait par un agent (Claude Opus) le 29 décembre 2026 par lecture du web ; non relu par un humain ; statut de chaque fait indiqué.
