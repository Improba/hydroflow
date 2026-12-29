# Bibliographie scientifique

Ce fichier recense les publications, codes et jeux de données sur lesquels reposent la décision de schéma 2D (lot R-A1) et les fiches de modèle (lot R-A2) de la phase R0. Il dit, pour chaque source, quelle version a été lue, à quelle adresse, et ce que le projet en tire ; puis, pour chaque affirmation dont dépend la décision de schéma, sur quoi elle repose. Les fiches de modèle et la décision d'architecture renvoient ici par la clé de chaque entrée.

Les lectures ont été faites par des agents le 29 décembre 2026 (relevés à la source du schéma 2D, des couplages multi-échelles et des codes tiers, lectures et contrôles du contradicteur, qui relève d'un autre fournisseur de modèles), sans relecteur humain.

## Statuts

Chaque entrée de la partie 1 et chaque affirmation de la partie 2 porte un des quatre statuts suivants, au sens exact ci-dessous.

- **source consultée** : le texte a été ouvert et le passage lu par un agent ; l'adresse et l'emplacement (équation, section, page) sont donnés, pour la version effectivement ouverte.
- **dérivation recoupée** : le résultat a été dérivé par le projet, puis recoupé par un programme (calcul symbolique, tirages, optimisation) ou par un second fournisseur de modèles ; le renvoi au recoupement est donné.
- **relevé indirect** : le fait est cité par une source ouverte ou tiré d'une notice (page d'éditeur, base bibliographique, extrait de moteur de recherche, métadonnées d'archive) ; le texte d'origine n'a pas été lu.
- **hypothèse** : le fait n'a été ni lu ni recoupé (déduction d'un seul agent, texte non ouvert, connaissance antérieure non confirmée).

Un fait garde le statut de la lecture la plus faible qui le porte : un relevé indirect reste indirect tant que le texte d'origine n'a pas été lu. Quand deux statuts coexistent (par exemple une formule lue à la source et une conséquence dérivée), les deux sont écrits.

Conventions : les clés sont en minuscules, de la forme `auteurANNEEmot` ; `sd` remplace l'année quand les relevés ne la donnent pas. « Titre non recopié dans les relevés » signifie que les agents ont noté la revue, le volume ou le DOI, mais pas le titre : il n'est pas complété ici de mémoire. Les numéros d'équation renvoient à la version lue, précisée à chaque fois ; quand un agent a lu la prépublication et le contradicteur la version publiée, les deux numérotations sont données. Les preuves du contradicteur (programmes de contrôle et leurs sorties) vivent aujourd'hui hors du dépôt : elles sont désignées comme « essai du contradicteur du 29 décembre 2026, à verser sous `validation/reports/gates/r0/` ».

---

## Partie 1. Références

### 1.1. Reconstruction hydrostatique, équilibre et positivité

#### `audusse2004hydrostatic`

- **Référence** : Audusse, Bouchut, Bristeau, Klein, Perthame, SIAM J. Sci. Comput. 25(6), 2050-2065, 2004, DOI 10.1137/S1064827503431090 (vérifié sur OpenAlex). Titre non recopié dans les relevés.
- **Versions lues** : (1) prépublication NTNU 2003-044, PostScript converti en texte, https://www.math.ntnu.no/conservation/2003/044.ps.gz (page d'accueil https://www.math.ntnu.no/conservation/2003/044.html), lue par l'agent du relevé du schéma 2D ; (2) version publiée, copie hébergée par UC Santa Cruz, https://creativecoding.soe.ucsc.edu/courses/cs488/finalprojects/shallow/Reference%20Papers/file_2004_siam.pdf, et copie indexée de la Freie Universität Berlin, https://publications.imp.fu-berlin.de/478/1/file_2004_siam.pdf#page=7, lues par le contradicteur.
- **Statut** : source consultée (les deux versions).
- **Ce que le projet en tire** : la reconstruction hydrostatique d'ordre 1 et ses corrections de pression ; le théorème d'équilibre, de positivité et d'entropie semi-discrète ; la condition de CFL par interface sans facteur 1/2. Numérotation de la prépublication : reconstruction éq. (2.8) et (2.13), cote d'interface éq. (2.9), états éq. (2.12), flux corrigés éq. (2.14) à (2.16), théorème 2.1, proposition 2.2 éq. (2.29) à (2.32), ordre 2 au théorème 3.1, extension 2D en section 4.2. Numérotation de la version publiée : système éq. (1.1), reconstruction et corrections éq. (2.9) à (2.16), Euler explicite éq. (2.28), proposition 2.2 éq. (2.29) à (2.33).

#### `audusse2005bristeau`

- **Référence** : Audusse et Bristeau, J. Comput. Phys. 206(1), 311-333, 2005, DOI 10.1016/j.jcp.2004.12.016. Titre non recopié dans les relevés.
- **Version lue** : aucune. HAL inria-00070738 refusé par une protection anti-robots.
- **Statut** : hypothèse (texte non ouvert ; référence notée par l'agent sans lecture).
- **Ce que le projet en tire** : rien pour l'instant. Voir la partie 3.

#### `bouchut2004book`

- **Référence** : livre de Bouchut (2004). Titre et éditeur non recopiés dans les relevés.
- **Version lue** : aucune (non accessible).
- **Statut** : hypothèse (non ouvert).
- **Ce que le projet en tire** : rien pour l'instant. Voir la partie 3.

#### `chen2017reconstruction`

- **Référence** : Chen et Noelle, « A New Hydrostatic Reconstruction Scheme Based on Subcell Reconstructions », SIAM J. Numer. Anal. 55(2), 758-784, 2017, DOI 10.1137/15M1053074 (titre et pages vérifiés sur OpenAlex). Le titre a changé entre la prépublication et la version publiée.
- **Versions lues** : (1) rapport IGPM 440, RWTH Aachen, décembre 2015, titre « A new hydrostatic reconstruction scheme motivated by the wet-dry front », https://www.igpm.rwth-aachen.de/Download/reports/pdf/IGPM440.pdf, lu par l'agent du relevé du schéma 2D ; (2) version publiée, lue par le contradicteur : LECTURES cite la copie de l'archive de Tsinghua, https://archive.ymsc.tsinghua.edu.cn/pacm_download/601/11911-SINUM-2017-Chen.pdf#page=1 (ouverte par la copie indexée), et RELECTURE cite le PDF de RWTH Aachen, https://www.igpm.rwth-aachen.de/Download/reports/noelle/2017.ChenNoelle_SINUM_M105307_newHR.pdf, en notant que la copie de Tsinghua n'a pas répondu en accès direct.
- **Statut** : source consultée (les deux versions).
- **Ce que le projet en tire** : la nouvelle cote d'interface et ses termes sources ; la fraction de gravité captée sur pente uniforme pour Audusse, Morales de Luna et Chen et Noelle ; le HLL à vitesses bornées par zéro. Numérotation du rapport IGPM 440 : interfaces éq. (2.2) et (2.3), rappel d'Audusse éq. (2.5) à (2.8), reconstruction éq. (2.15) à (2.18), positivité théorème 4.2, équilibre théorème 4.5, entropie théorème 4.8 et éq. (4.43), HLL de la preuve d'entropie remarque 4.9 éq. (4.60) et (4.61), CFL `dt/dx max(|u_i| + a_i) < 1/2` en section 5, fractions de gravité éq. (5.5) à (5.8) et figure 6 (section 5.2), Malpasset en section 5.6. Numérotation de la version publiée : interfaces et états éq. (2.2) à (2.4), reconstruction et sources éq. (2.15) à (2.18), HLL, vitesses et sens du flux de masse au contact du vide éq. (2.19) à (2.21), égalité des hauteurs avec Audusse éq. (3.36) (lue avec (3.37) et (3.38)), positivité semi-discrète sous (2.21) théorème 4.1, équilibre théorème 4.3, entropie semi-discrète théorème 4.6, CFL en section 5.1, écoulement en lame mince sur pente en section 5.3 et figures 5 à 7.

#### `delestre2012limitation`

- **Référence** : Delestre, Cordier, Darboux, James, C. R. Math. Acad. Sci. Paris 350(13-14), 677-681, 2012, DOI 10.1016/j.crma.2012.08.004 (vérifié sur OpenAlex). Titre non recopié dans les relevés.
- **Versions lues** : arXiv:1206.4986v2 du 12/08/2012, https://arxiv.org/pdf/1206.4986v2 (agent du relevé et contradicteur) ; édition publiée sur Numdam, https://www.numdam.org/item/CRMATH_2012__350_13-14_677_0.pdf#page=1 (contradicteur). Même numérotation dans les deux lectures.
- **Statut** : source consultée.
- **Ce que le projet en tire** : la réécriture de la reconstruction (éq. 8), le critère de non-validité de la proposition 2.1 (éq. 9), le mécanisme de sous-estimation de la pente apparente (section 2.2, figure 1), le cas du plan incliné et son profil stationnaire (section 3, éq. 10).

#### `moralesdeluna2013reliability`

- **Référence** : Morales de Luna, Castro Díaz, Parés, 2013. Revue et titre non recopiés dans les relevés ; l'année est celle que donnent Chen et Noelle.
- **Versions lues** : prépublication arXiv:1210.6265, https://arxiv.org/pdf/1210.6265, sections 2.1 et 3.3, éq. (2.6) à (2.12) et (3.7) à (3.12), proposition 3.1, annexe A (contradicteur). La modification est aussi rappelée par Chen et Noelle, rapport IGPM 440, section 2.2, éq. (2.11) à (2.14).
- **Statut** : source consultée.
- **Ce que le projet en tire** : la reconstruction hydrostatique modifiée par un critère d'énergie, dont la fraction de gravité vaut `1/2` au-delà de `r = 1` ; la variante de Roe à source décentrée, équilibrée pour le lac mouillé mais dont les formules brutes admettent des hauteurs négatives (calcul du contradicteur, partie 2).

#### `bouchut2010subsonic`

- **Référence** : Bouchut et Morales de Luna, 2010, page SIAM https://epubs.siam.org/doi/10.1137/090758416 (résumé public). Revue et titre non recopiés dans les relevés.
- **Version lue** : copie d'auteur, https://perso.math.u-pem.fr/bouchut.francois/publications/subsonic.pdf#page=1, sections 3.1 à 3.4, éq. (3.1), (3.18), (3.28), (3.45), (3.46), théorème 3.12, lue par le contradicteur dans les pages indexées (l'accès direct a échoué).
- **Statut** : source consultée.
- **Ce que le projet en tire** : une reconstruction subsonique qui équilibre les états stationnaires de Bernoulli ; fraction de gravité calculée par le contradicteur (partie 2).

#### `berthon2012upwind`

- **Référence** : Berthon et Foucher, J. Comput. Phys. 231(15), 4993-5015, 2012 (référence de publication donnée par Delestre et al. 2012 : relevé indirect). Titre non recopié dans les relevés.
- **Versions lues** : deux PDF ouverts des auteurs, dont la correspondance avec l'article publié n'est pas établie : (1) https://www.math.sciences.univ-nantes.fr/~berthon/articles/upwind_hydro.pdf, lu par l'agent du relevé : condition 1D éq. (2.11), lemme 3 (combinaison convexe de schémas 1D), théorème 4 et éq. (5.12), (5.13) sur maillages non structurés, figures 12 et 13 ; (2) https://www.math.sciences.univ-nantes.fr/~berthon/articles/hydrostatic_upwind.pdf, lu par le contradicteur : éq. (5) à (7), théorème 1, section 4 (la démonstration de la positivité est omise dans cette version).
- **Statut** : source consultée (les deux PDF) ; relevé indirect (référence de publication).
- **Ce que le projet en tire** : une condition suffisante de positivité sur maillage non structuré écrite avec un facteur 1/2 ; un schéma « hydrostatic upwind » qui garde la positivité et n'a pas le défaut de Delestre et al. sur l'essai du plan incliné.

#### `xing2010positivity`

- **Référence** : Xing, Zhang, Shu, Adv. Water Resour. 33, 2010. Titre et pages non recopiés dans les relevés.
- **Version lue** : prépublication, https://www.math.purdue.edu/~zhan1966/research/paper/XZS2010.pdf.
- **Statut** : source consultée.
- **Ce que le projet en tire** : positivité de l'ordre 1 avec reconstruction hydrostatique et flux de Lax-Friedrichs sous `lambda alpha <= 1` en 1D (lemme 3.1, éq. 3.4) ; condition 2D sur rectangles en somme sur les directions (proposition 5.1, éq. 5.8).

#### `castro2007pares`

- **Référence** : Castro, Pardo, Parés, 2007. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité dans la conclusion de Delestre et al. (2012).
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : selon Delestre et al., ce schéma n'a pas le défaut de la reconstruction hydrostatique, mais sa positivité n'est pas garantie.

### 1.2. Solveurs de Riemann et vitesses d'onde

#### `toro2001shock`

- **Référence** : Toro, livre de 2001, Wiley ; la notice de l'éditeur porte l'intitulé « Shock-Capturing Methods for Free-Surface Shallow Flows » et l'ISBN 978-0-471-98766-6 dans son adresse.
- **Version lue** : notice de l'éditeur, https://www.wiley-vch.de/en/areas-interest/engineering/mechanical-engineering-10me/fluid-mechanics-10me3/shock-capturing-methods-for-free-surface-shallow-flows-978-0-471-98766-6, qui donne le sommaire (contradicteur) ; les chapitres n'étaient pas visibles. Le livre lui-même n'a pas été ouvert.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : la formulation HLLC est lue chez Xia et al. (2017), qui renvoient à ce livre ; elle n'est pas vérifiée dans le livre.

#### `toro1994hllc`

- **Référence** : Toro, Spruce, Speares, Shock Waves 4(1), 25-34, 1994 (article original du HLLC). Titre non recopié dans les relevés.
- **Version lue** : aucune ; réf. [24] de la bibliographie de DiffSWE2d, https://arxiv.org/pdf/2609.11426.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : l'origine du HLLC, citée par FullSWOF pour le décentrement de la vitesse transverse.

#### `toro2019hllc`

- **Référence** : Toro, Shock Waves 29(8), 1065-1082, 2019 (synthèse sur le HLLC). Titre non recopié dans les relevés.
- **Version lue** : aucune ; réf. [25] de la bibliographie de DiffSWE2d.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : rien de plus que la référence.

#### `liang2004quadtree`

- **Référence** : Liang, Borthwick, Stelling, « Simulation of dam and dyke break hydrodynamics on dynamically adaptive quadtree grids », 2004. Revue non recopiée dans les relevés.
- **Version lue** : copie avec transcription publique, https://www.academia.edu/115962444/Simulation_of_dam_and_dyke_break_hydrodynamics_on_dynamically_adaptive_quadtree_grids, éq. (11) à (17), recoupée par le contradicteur avec les équations de la thèse de Xia (la transcription aplatit certaines racines carrées).
- **Statut** : source consultée.
- **Ce que le projet en tire** : une formulation HLLC avec contact et lit sec, comparée à celle du projet (énoncé D4 de la relecture).

#### `lai2012dg`

- **Référence** : Lai, thèse « Modeling one and two dimensional shallow water flows with discontinuous Galerkin method », Clemson, 2012 (notice https://open.clemson.edu/all_dissertations/910/).
- **Version lue** : transcription publique, https://www.academia.edu/84989448/Modeling_one_and_two_dimensional_shallow_water_flows_with_discontinuous_Galerkin_method, éq. (4.17), (4.20) et (4.21) (contradicteur).
- **Statut** : source consultée.
- **Ce que le projet en tire** : les deux couples complets de vitesses d'onde au lit sec.

### 1.3. Schéma de Xia et al. et frottement

#### `xia2017srm`

- **Référence** : Xia, Liang, Ming, Hou, Water Resour. Res. 53(5), 3730-3759, 2017, DOI 10.1002/2016WR020055. Titre non recopié dans les relevés.
- **Versions lues** : PDF de l'éditeur (CC BY) déposé à Loughborough, https://ndownloader.figshare.com/files/17072888 (agent du relevé ; l'extraction a altéré des signes, rétablis par l'agent, et le signe de l'éq. 29 est perdu) ; article intégral en HTML chez l'éditeur, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2016WR020055, sections 2 et 4.2 (contradicteur, équations en images recoupées avec la thèse de Xia).
- **Statut** : source consultée.
- **Ce que le projet en tire** : la méthode de reconstruction de surface (SRM), éq. (24) à (34) ; la source de pente, éq. (32) ; le frottement implicite par Newton-Raphson, éq. (35) à (41) ; l'analyse des traitements antérieurs du frottement, éq. (13) à (17) ; le pas de temps, éq. (42) ; la formulation HLLC de l'annexe A1, éq. (A1) à (A8) ; les essais des sections 5.1 à 5.6. Même numérotation dans les deux lectures pour la section 4.2.

#### `xia2017these`

- **Référence** : Xia, thèse, Newcastle University, 2017, https://theses.ncl.ac.uk/jspui/bitstream/10443/3798/1/Xia%20X.%202017.pdf.
- **Version lue** : PDF de la thèse (contradicteur), section 4.4.2, éq. (4.23) à (4.41), dont le HLLC en (4.31) à (4.38).
- **Statut** : source consultée.
- **Ce que le projet en tire** : les équations de la SRM et du HLLC en clair, pour recouper l'article.

#### `xia2018friction`

- **Référence** : Xia et Liang, Adv. Water Resour. 117, 87-97, 2018, DOI 10.1016/j.advwatres.2018.05.004. Titre non recopié dans les relevés.
- **Version lue** : PDF de l'éditeur déposé, https://ndownloader.figshare.com/files/17071943.
- **Statut** : source consultée.
- **Ce que le projet en tire** : la solution fermée du frottement implicite, section 3.3, éq. (21) à (37), dont l'éq. (34) ; la limite `dt -> infini` (section 3.4) ; la SRM réécrite, éq. (10) à (18) ; CFL = 1,0 avec la distance centre-arête, éq. (40).

#### `lu2018comment`

- **Référence** : Lu et al., commentaire sur Xia et al. (2017), Water Resour. Res., DOI 10.1002/2017WR021563, 2018.
- **Version lue** : HTML de l'éditeur, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2017WR021563, section 3 (contradicteur).
- **Statut** : source consultée.
- **Ce que le projet en tire** : la SRM produit des oscillations en transitoire selon ces auteurs.

#### `xia2018reply`

- **Référence** : Xia et al., réponse au commentaire de Lu et al., Water Resour. Res., DOI 10.1002/2017WR021696, 2018.
- **Version lue** : HTML de l'éditeur, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2017WR021696 (contradicteur).
- **Statut** : source consultée.
- **Ce que le projet en tire** : la discussion par les auteurs de l'effet observé des oscillations.

#### `bristeau2001rr4282`

- **Référence** : Bristeau et Coussin, rapport INRIA RR-4282, 2001. Titre non recopié dans les relevés.
- **Version lue** : aucune (HAL refusé par une protection anti-robots) ; la formule du frottement semi-implicite est lue chez FullSWOF.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : l'origine du frottement semi-implicite de FullSWOF.

#### `liang2009marche`

- **Référence** : Liang et Marche, 2009. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité et analysé par Xia et al. (2017), éq. (16) et (17), et par Xia et Liang (2018), section 1.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : un fractionnement du frottement dont la vitesse d'équilibre est fausse, `u_inf = u*/2`, selon Xia et al. ; et un bornage qui ramène la vitesse vers zéro.

#### `burguete2008friction`

- **Référence** : Burguete et al., 2008. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité par Xia et al. (2017), section 3.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : le bornage du frottement, qui relaxe vers 0 au lieu de l'équilibre selon Xia et al.

#### `song2011friction`

- **Référence** : Song et al., 2011. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité par Xia et al. (2017), éq. (13) à (15).
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : l'« ancien implicite » reformulé explicite, dont la vitesse d'équilibre est fausse selon Xia et al.

### 1.4. Convergence, solutions analytiques et logiciels de référence

#### `banks2008convergence`

- **Référence** : Banks, Aslam, Rider, J. Comput. Phys. 227(14), 6985-7002, 2008. Titre non recopié dans les relevés.
- **Version lue** : version LLNL-JRNL-402386, https://www.osti.gov/servlets/purl/945128.
- **Statut** : source consultée.
- **Ce que le projet en tire** : ordre 1 en L1 sur les chocs, `p/(p+1)` sur un contact mobile avec diffusion numérique non nulle pour un schéma d'ordre p, donc 1/2 à l'ordre 1 (résumé, section 2) ; taux mesurés de 0,49 à 0,515 (table 1) ; ordre 1 en L1 sur un coin (annexe A).

#### `delestre2013swashes`

- **Référence** : Delestre et al., SWASHES, Int. J. Numer. Methods Fluids 72, 269-300, 2013, DOI 10.1002/fld.3741 (DOI lu sur la page arXiv, pages citées par FullSWOF 2014 : relevé indirect pour la version publiée).
- **Version lue** : arXiv:1110.0288v7 du 21/01/2016, notice https://arxiv.org/abs/1110.0288v7 et PDF https://arxiv.org/pdf/1110.0288v7 (agent du relevé et contradicteur). La notice indique que la version publiée contient des erreurs et que la v7 est corrigée, sans liste des corrections.
- **Statut** : source consultée (v7) ; relevé indirect (version publiée).
- **Ce que le projet en tire** : la liste des solutions analytiques (tables 1 et 3) ; `g = 9,81` m/s² (section 2.1) ; Stoker et Ritter (sections 4.1.1 et 4.1.2, pages imprimées 22 à 24, formules sans numéro) ; Dressler, solution approchée (section 4.1.3) ; coquilles de la source MacDonald (remarque 2, section 3.5).

#### `swashes2025pypi`

- **Référence** : paquet Python `swashes` 1.5.0 du 25/04/2025, licence déclarée CECILL-2.0, archive `swashes-1.5.0.tar.gz`, SHA-256 `dac39c32073b20d451e6bc88d8fb69e757d1bb947c91165e7247b7cd8c3ce62c`, emballé par un tiers (dépôt github.com/lrntct/swashes-python) et repris par conda-forge.
- **Version lue** : métadonnées https://pypi.org/pypi/swashes/json et recette https://github.com/conda-forge/swashes-feedstock (`recipe/meta.yaml`). Le site officiel https://www.idpoisson.fr/swashes/ répondait HTTP 503 le 29 décembre 2026.
- **Statut** : source consultée (métadonnées).
- **Ce que le projet en tire** : une source téléchargeable de SWASHES ; elle n'est pas utilisée comme dépendance.

#### `delestre2014fullswof`

- **Référence** : Delestre et al., « FullSWOF: A free software package for the simulation of shallow water flows », arXiv:1401.4125, version v3 du 13/02/2025.
- **Version lue** : https://arxiv.org/pdf/1401.4125v3.
- **Statut** : source consultée.
- **Ce que le projet en tire** : la constante de CFL selon la dimension et l'ordre (section 4.2, éq. 12) ; le HLL à valeurs propres extrêmes (éq. 11) ; le décentrement de la vitesse transverse en 2D (fin de la section 4) ; le frottement semi-implicite en Manning et en Darcy-Weisbach (section 4.3.2) ; la licence CeCILL-V2 (section 5) ; les cas de la section 6.

#### `fullswof2012arxiv`

- **Référence** : article de 2012 sur FullSWOF, arXiv:1204.3210v2. Auteurs et titre non recopiés dans les relevés.
- **Version lue** : https://arxiv.org/pdf/1204.3210v2.
- **Statut** : source consultée.
- **Ce que le projet en tire** : `n_CFL = 0,5` à l'ordre 2 et 1 à l'ordre 1, écrit en 1D (section III.3, éq. 18) ; frottement semi-implicite en Darcy-Weisbach (éq. 14).

#### `fullswof2020code`

- **Référence** : code FullSWOF_2D, dernière version officielle connue 1.09.02 du 09/07/2020 (extrait de recherche Software Heritage), licence CeCILL-V2 selon l'article de 2014.
- **Version lue** : aucune source ; https://www.idpoisson.fr/fullswof/ répondait HTTP 503, https://sourcesup.renater.fr/projects/fullswof-2d/ ne répondait pas, l'ancienne adresse de l'université d'Orléans renvoyait 404 et Software Heritage refuse les accès automatisés (29 décembre 2026).
- **Statut** : relevé indirect (version) ; source consultée pour la licence dans l'article (`delestre2014fullswof`), fichier LICENSE non lu.
- **Ce que le projet en tire** : candidat oracle écarté faute de source officielle téléchargeable.

### 1.5. Codes sur carte graphique et performance publiée

#### `caviedes2023serghei`

- **Référence** : Caviedes-Voullième et al., SERGHEI-SWE v1.0, Geosci. Model Dev. 16, 977-1008, 2023, DOI 10.5194/gmd-16-977-2023. Titre non recopié dans les relevés.
- **Version lue** : https://gmd.copernicus.org/articles/16/977/2023/gmd-16-977-2023.pdf (barres de fraction perdues à l'extraction, lecture par un second outil concordante).
- **Statut** : source consultée.
- **Ce que le projet en tire** : volumes finis d'ordre 1, Euler explicite, Roe augmenté, frottement décentré ; pas de temps par le maximum directionnel, CFL <= 0,5 (section 2, éq. 4) ; calcul en double précision ; performance (section 7) ; erreurs chiffrées des tables 2, 3, A1, A2 avec la norme non pondérée de l'éq. (A3) ; SWASHES version 1.03 (section 4) ; licence BSD 3 clauses (disponibilité du code) ; la table 1 attribue une licence BSD à LISFLOOD-FP 8.0 et à TRITON.

#### `serghei2025code`

- **Référence** : code SERGHEI-SWE, étiquette `v2.1.0` (commit du 14/02/2025) ; archives Zenodo v1.0 (7041423, MD5 `a974cc21475fe3eaf89a0e174ffadcf2`), v1.2.0 (8159947, MD5 `7383983422d62ae296e41f19af39a6b8`), v2.0.0 (13166466, MD5 `abfabfeabede7802ec0c152c33b6c5fc`) ; archive des cas de la v1.0 (Zenodo 7041392, CC-BY-4.0, MD5 `3adb4855d67123ccf254a4372e9f9815`).
- **Version lue** : fichier `https://gitlab.com/serghei-model/serghei/-/raw/master/LICENSE`, README, API GitLab des étiquettes, API Zenodo, arbre du dépôt `serghei-model/serghei_testcases` au commit `3e009188b35708d67159c2024a09305413575cd7`.
- **Statut** : source consultée.
- **Ce que le projet en tire** : licence BSD 3 clauses lue dans le fichier ; premier choix de code tiers servant d'oracle (lot R-B3).

#### `sbacpad2025serghei`

- **Référence** : article SERGHEI présenté à SBAC-PAD 2025. Auteurs et titre non recopiés dans les relevés.
- **Version lue** : résumé (relevé des couplages).
- **Statut** : source consultée (résumé).
- **Ce que le projet en tire** : mise à l'échelle forte jusqu'à 1024 cartes graphiques avec une efficacité supérieure à 90 % (Frontier, JUWELS, JEDI, Aurora).

#### `moraleshernandez2021triton`

- **Référence** : Morales-Hernández et al., TRITON, Environ. Model. Softw. 141, 105034, 2021. Titre non recopié dans les relevés.
- **Version lue** : manuscrit accepté, https://www.osti.gov/servlets/purl/1783054 (section 2, essai sans frottement) ; le relevé des couplages n'a lu que le résumé OSTI.
- **Statut** : source consultée.
- **Ce que le projet en tire** : Roe augmenté, CFL <= 0,5 par le maximum directionnel, un essai à 0,45 ; Harvey (comté de Harris) à 10 m, environ 68 millions de mailles, 10 jours en moins de 30 min sur plusieurs V100 de Summit ; précision flottante non indiquée dans le manuscrit lu.

#### `triton2026code`

- **Référence** : code TRITON 2.1.1 du 14/08/2026, archive `triton-2.1.1.tar.gz` avec fichier `.sha256`, sous-modules Kokkos et yaml-cpp inclus, `Dockerfile` fourni.
- **Version lue** : https://github.com/triton-hydro/triton/blob/2.1.1/LICENSE, README, `doc/introduction.rst`, `doc/papers.rst`.
- **Statut** : source consultée.
- **Ce que le projet en tire** : licence BSD 3 clauses lue dans le fichier ; candidat écarté (même lignée que SERGHEI, pas de chiffres écrits vérifiés).

#### `shaw2021lisflood`

- **Référence** : Shaw et al., LISFLOOD-FP 8.0, Geosci. Model Dev. 14, 3577-3602, 2021. Titre non recopié dans les relevés.
- **Version lue** : https://gmd.copernicus.org/articles/14/3577/2021/gmd-14-3577-2021.pdf.
- **Statut** : source consultée.
- **Ce que le projet en tire** : FV1 (HLL, Courant maximal 0,5 imposé par le traitement équilibré du sec et mouillé) et DG2 (Courant 0,33) (sections 2.1 et 2.2) ; calcul en double précision ; GPU V100 2,5 à 4 fois 16 cœurs au-delà d'un million d'éléments ; DG2 sur grille 2 à 4 fois plus grossière concurrence FV1 et ACC (résumé, conclusion) ; licence GPL v3.

#### `lisfloodfp2023v81`

- **Référence** : LISFLOOD-FP 8.1, Geosci. Model Dev. 16, 2391-2413, 2023. Auteurs et titre non recopiés dans les relevés.
- **Version lue** : résumé (relevé du schéma 2D).
- **Statut** : source consultée (résumé).
- **Ce que le projet en tire** : ACC (inertie locale) sur GPU, en grille uniforme et non uniforme par multi-ondelettes ; ACC GPU 2 à 28 fois le CPU, non uniforme jusqu'à 320 fois ; 8.1 n'est pas une version FV2 ; licence GPL v3. Le relevé des couplages décrit 8.1 comme une adaptativité statique par (multi)ondelettes (relevé indirect).

#### `chowdhury2025lisflood82`

- **Référence** : Chowdhury et Kesserwani, LISFLOOD-FP 8.2, Geosci. Model Dev. 18, 9827-9854, 2025. Titre non recopié dans les relevés.
- **Version lue** : https://gmd.copernicus.org/articles/18/9827/2025/ (relevé des couplages) ; le relevé du schéma 2D le cite seulement (relevé indirect).
- **Statut** : source consultée.
- **Ce que le projet en tire** : adaptativité dynamique MWDG2 sur carte graphique, seuil d'erreur unique, plus grande grille uniforme de départ 4096 x 4096 (environ 16,8 millions de mailles) sur A100 80 Go, accélérations de 1,2 à 4,5 ; grille adaptative unique, ni emboîtement ni couplage à sens unique ; GPL v3.

#### `rehman2026lisflood83`

- **Référence** : Rehman, Teferle, Kesserwani, LISFLOOD-FP 8.3, prépublication EGUsphere egusphere-2026-6299, discussion ouverte le 09/12/2026. Titre non recopié dans les relevés.
- **Version lue** : https://egusphere.copernicus.org/preprints/2026/egusphere-2026-6299/egusphere-2026-6299.pdf (résumé, section 2.4, section 4, disponibilité du code).
- **Statut** : source consultée.
- **Ce que le projet en tire** : FV1 de Shaw et al. inchangé (HLL, topographie équilibrée, Manning implicite) ; aucun schéma changé, gain par la mémoire ; calcul en simple précision ; chiffres de performance de l'Alzette et de l'essai EA 4 (partie 2) ; licence GPL v3.

#### `lisfloodfp2026zenodo`

- **Référence** : notice Zenodo 13121119 « LISFLOOD-FP 8.3 hydrodynamic model » du 13/10/2026, `LISFLOOD-FP-8.3.zip`, MD5 `abaa2e41b58f6c7df4443274bf130d4a`, licence déclarée GPL-2.0.
- **Version lue** : https://zenodo.org/api/records/13121119 (métadonnées seulement ; fichier LICENSE non lu).
- **Statut** : source consultée (métadonnées).
- **Ce que le projet en tire** : la notice mentionne les solveurs FV1, FV2 et DG2 et un moteur CUDA ; la licence déclarée contredit celle des articles (partie 2).

#### `xia2019hipims`

- **Référence** : Xia et al., HiPIMS, Adv. Water Resour. 132, 103392, 2019. Titre non recopié dans les relevés.
- **Version lue** : manuscrit R1, https://ndownloader.figshare.com/files/17232146 (section 5.3, table 5) ; manuscrit du dépôt figshare 9592013 (ligne indiquant que la SRM est implantée).
- **Statut** : source consultée.
- **Ce que le projet en tire** : Godunov d'ordre 1, HLLC, SRM, frottement implicite, multi-GPU ; Eden (2500 km²) à 5 m, 100 millions de mailles, 96 h d'événement en 37,5 h sur 8 Tesla K80 ; 10 m, 25 millions de mailles en 4,5 h ; précision et licence non relevées.

#### `rim2d2024frontiers`

- **Référence** : RIM2D, Frontiers in Water 2024, DOI 10.3389/frwa.2024.1310182. Auteurs et titre non recopiés dans les relevés.
- **Version lue** : https://public-pages-files-2025.frontiersin.org/journals/water/articles/10.3389/frwa.2024.1310182/pdf.
- **Statut** : source consultée.
- **Ce que le projet en tire** : inertie locale en Fortran CUDA, Tesla P100, plus de 100 fois plus rapide que le temps réel sur environ 26 km² et plus d'un million de mailles ; précision et licence non relevées.

#### `li2026inunda`

- **Référence** : Z. Li, « A GPU-Native, Agent-enabled, Differentiable Solver for High-Resolution Flood Inundation Modeling » (Inunda), arXiv:2607.09614, 10/07/2026.
- **Version lue** : https://arxiv.org/pdf/2607.09614 (sections 2 et 3), https://arxiv.org/abs/2607.09614 et https://arxiv.org/html/2607.09614.
- **Statut** : source consultée.
- **Ce que le projet en tire** : inertie locale conservative en PyTorch, `dt = C dx / sqrt(g h_max)` avec C = 0,4 ; Brays Bayou, 1,2 million de mailles à 10 m, 6 jours, 949 079 pas en 254 s sur A100 ; précision non indiquée ; le texte lu ne définit pas « agent-enabled ».

#### `xu2026diffswe`

- **Référence** : Z. Xu, DiffSWE2d, arXiv:2609.11426, 10/09/2026. Titre non recopié dans les relevés.
- **Version lue** : https://arxiv.org/pdf/2609.11426 (section 2.2) et https://arxiv.org/abs/2609.11426.
- **Statut** : source consultée.
- **Ce que le projet en tire** : HLLC, MUSCL minmod, prédicteur-correcteur d'ordre 2, reconstruction d'Audusse puis de Chen et Noelle ; `dt = CFL / (a_x/dx + a_y/dy)` (somme sur les directions) ; aucun débit publié ; licence du code non relevée.

#### `backhaus2026warpflow`

- **Référence** : Backhaus et Stamm (TU Dresden), WarpFlow v1.0, prépublication EGUsphere egusphere-2026-5446, discussion ouverte le 05/11/2026 ; paquet de reproductibilité Zenodo 10.5281/zenodo.22276867. Titre non recopié dans les relevés.
- **Version lue** : https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/egusphere-2026-5446.pdf (résumé, section 2.4, éq. 25, section 3, section 6.2, table 10) et page de discussion https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/ (rapports des deux rapporteurs ; la réponse des auteurs en pièce jointe n'a pas été lue).
- **Statut** : source consultée.
- **Ce que le projet en tire** : grille décalée C sans solveur de Riemann, quantité de mouvement semi-implicite sous forme advective ; CFL de 0,95 sur une vitesse sommée ; simple précision imposée sur GPU ; chiffres de Dresde (partie 2) ; licence AGPL v3 ; critiques des rapporteurs.

#### `brodtkorb2019precision`

- **Référence** : Brodtkorb et Holm, arXiv:1912.02457. Titre non recopié dans les relevés.
- **Version lue** : https://arxiv.org/pdf/1912.02457 (section 3, éq. 22).
- **Statut** : source consultée.
- **Ce que le projet en tire** : en simple précision, formuler en `h` est inexact quand la profondeur domine l'onde ; la parade publiée est de conserver l'écart à une cote de référence ; désingularisation de Kurganov pour `u = hu/h` près du sec.

#### `brodtkorbsdgpu`

- **Référence** : Brodtkorb, Hagen, Lie, Natvig, « Simulation and visualization of the Saint-Venant system using GPUs ». Revue et année non recopiées dans les relevés.
- **Version lue** : prépublication, https://andreas.folk.ntnu.no/papers/sw10.pdf (section 5.1, figure 9).
- **Statut** : source consultée.
- **Ce que le projet en tire** : la simple précision viole la conservation de la masse au niveau de l'arrondi, même sur fond plat ; avec sec et bathymétrie variable, l'erreur du schéma domine.

#### `brodtkorb2012single`

- **Référence** : Brodtkorb, Sætra, Altinakar, 2012. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; résultat de recherche sur la notice SINTEF https://www.sintef.no/en/publications/publication/888971.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : l'affirmation que le matériel en simple précision suffit pour des simulations réelles.

#### `kesserwani2012liang`

- **Référence** : Kesserwani et Liang, 2012. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité par LISFLOOD-FP 8.0, section 2.2.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : l'origine du nombre de Courant maximal 0,5 du FV1 de LISFLOOD-FP.

#### `kesserwani2020sharifian`

- **Référence** : Kesserwani et Sharifian, 2020. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité par LISFLOOD-FP 8.0, section 1.
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : DG2 « 4 à 12 fois plus lent par élément » qu'un FV1 selon le cas.

#### `ayog2021`

- **Référence** : Ayog et al., 2021. Revue et titre non recopiés dans les relevés.
- **Version lue** : aucune ; cité par LISFLOOD-FP 8.0 et par SERGHEI (section 2).
- **Statut** : relevé indirect.
- **Ce que le projet en tire** : accélérations du DG2 de 2,6 puis 2 fois ; l'ordre 1 présenté comme « choix pragmatique » aux très hautes résolutions.

### 1.6. Codes tiers candidats comme oracle

Instruits pour le lot R-B3 sans téléchargement ni installation ; seuls des README, documentations, fichiers LICENSE, fichiers de cas et articles ont été lus, aucun fichier source de solveur.

| Clé | Référence | Version lue et adresse | Statut | Ce que le projet en tire |
|---|---|---|---|---|
| `telemac2026code` | TELEMAC-MASCARET (TELEMAC-2D), étiquette `v9.1.2` du 01/10/2026 | `https://gitlab.pam-retd.fr/otm/telemac-mascaret/-/raw/v9.1.2/LICENSE.txt` ; documents `examples/telemac2d/{dambreak,thacker,bump,malpasset,friction}/doc/*.tex` ; cas `t2d_ritter-hllc.cas` | source consultée (licence, cas, documents) ; relevé indirect (construction, rôle des fichiers `f2d_*.slf`) | licence GPL v3 ; éléments finis et volumes finis (HLLC ordre 1, cinétique, Roe, WAF) sur triangles ; Malpasset avec mesures écrites P6 à P14 ; second choix d'oracle |
| `anuga2026code` | ANUGA 4.2.0 du 13/11/2026 ; 3.2.0 du 22/09/2025 recommandée | `https://github.com/anuga-community/anuga_core/blob/4.2.0/LICENSE.txt` ; `docs/source/mathematical_background.rst` ; `docker/README.md` ; `validation_tests/` ; https://pypi.org/pypi/anuga/json ; https://anuga.readthedocs.io/en/latest/reference/validation.html | source consultée | licence Apache 2.0 ; central-upwind de Kurganov, Noelle et Petrova sur triangles ; validation rejouable en deux commandes ; un fichier `CLAUDE.md` et un dossier `claude/` présents depuis le 29 mars 2026 (historique du fichier) |
| `clawpack2026geoclaw` | GeoClaw (Clawpack) v5.15.0 du 13/12/2026, sdist SHA-256 `5093b293660a847452d11d5ee211ef63a8e7b8c340ef7016efd358693f7cca3f` | `https://github.com/clawpack/geoclaw/blob/v5.15.0/LICENSE` ; `examples/tsunami/bowl-slosh/README.rst` ; https://www.clawpack.org/geoclaw.html | source consultée (licence, exemple, phrase sur les solveurs robustes au sec) ; relevé indirect (méthode, par les titres d'articles) | licence BSD 3 clauses ; un seul de nos contrôles (Thacker) |
| `basilisksdcode` | Basilisk, sans version étiquetée (dépôt darcs ou archive la plus récente) | http://basilisk.fr/src/COPYING, `/src/INSTALL`, `/src/saint-venant.h` | source consultée (licence, installation, documentation) ; relevé indirect (flux de Kurganov) | licence GPL v3 ; reconstruction d'Audusse, seuil sec par défaut 1e-10, arbre adaptatif ; écarté faute de version figée |
| `iber-sd` | Iber | recherche web | relevé indirect | gratuit après inscription, Windows ; aucune licence de code ouverte trouvée ; écarté |

### 1.7. Couplages multi-échelles et modèles locaux

Le détail factuel, avec les mêmes statuts, est dans `docs/science/couplages-etat-de-l-art.md`. Les entrées S1 à S22 de `docs/science/local-models.md`, section 7, y sont reprises quand elles désignent une publication, un code ou un jeu de données.

| Clé | Référence | Version lue et adresse | Statut | Ce que le projet en tire |
|---|---|---|---|---|
| `mintgen2018coupling` | Mintgen et Manhart, « A bi-directional coupling of 2D shallow water and 3D Reynolds-averaged Navier–Stokes models », J. Hydraul. Res. 56(6), 771-785, 2018, DOI 10.1080/00221686.2017.1419989 | résumé IAHR, http://www.iahr.org/library/infor?pid=4079 | source consultée (résumé) ; relevé indirect (méthode Dirichlet-Neumann, code shallowInterFoam) | couplage Saint-Venant 2D et RANS 3D à double sens (local-models S21) |
| `mintgen2018these` | Mintgen, thèse « Coupling of Shallow and Non-Shallow Flow Solvers – An Open Source Framework », TUM, 2018, mediaTUM 1369622 | aucune (page anti-robot) | relevé indirect | cadre libre de couplage |
| `zeng2020these` | Zeng (attribution par extraits), thèse « An Open Source 2D-3D Coupled Model for flood simulations », TUM, soutenance acceptée le 4 novembre 2020, mediaTUM 1546649 | aucune (page anti-robot) | relevé indirect | shallowInterFoamOL, couplage par recouvrement maille à maille (local-models S22) |
| `espinosapelaez-sd` | Espinosa Pelaez, mémoire de master « A flexible approach to 2D-3D coupling of a Shallow-Water Equation solver to OpenFOAM », TUM, mediaTUM 1577072 | aucune (page anti-robot) | relevé indirect | couplage par preCICE ; erreurs dépendant du sens de couplage et du régime |
| `choudhary-sd` | Choudhary et al., J. Hydraul. Eng., DOI 10.1061/JHEND8.HYENG-13631 ; volume 151(1) et année 2025 non confirmés | aucune (ASCE en erreur 403) | relevé indirect | couplage monolithique 2D et 3D hydrostatique dans AdH |
| `miglio2005coupling` | Miglio, Perotto, Saleri, « Model coupling techniques for free-surface flow problems », parties I et II, et « A multiphysics strategy for free surface flows », 2005 | notices | relevé indirect | couplages 1D-2D hydrostatiques et hiérarchie de modèles 2D ; pas de Navier-Stokes 3D trouvé |
| `fernandeznieto2010coupling` | Fernández-Nieto, Marin, Monnier, Computers & Fluids 39(6), 2010 | notice HAL hal-00908275 | relevé indirect | 1D global et 2D local superposés, double sens, schéma global bien équilibré |
| `blade2012coupling` | Bladé, Gómez-Valentín, Dolz et al., Adv. Water Resour. 42, 17-29, 2012 | extraits | relevé indirect | couplage 1D-2D conservatif par les flux, double sens |
| `moraleshernandez2013coupling` | Morales-Hernández, García-Navarro, Burguete, Brufau, Computers & Fluids 81, 26-44, 2013 | extraits | relevé indirect | couplage 1D-2D conservatif adapté au régime, double sens |
| `nwaigwe2017horizontal` | Nwaigwe et Dedner, « Horizontal Coupling Method », arXiv:1701.02577, 2017 | https://arxiv.org/abs/1701.02577 | source consultée | couplage 1D-2D bien équilibré, double sens (déduit du texte par l'agent) |
| `echeverribar2020hybrid` | Echeverribar, Morales-Hernández, Brufau, García-Navarro, J. Hydroinformatics, 2020 | notice https://zaguan.unizar.es/record/106750 | relevé indirect | couplage 1D sur processeur et 2D sur carte graphique, double sens |
| `barthelemy2014mascaret` | Barthélémy et al., 2014 | extraits | relevé indirect | recouvrement MASCARET-TELEMAC, double sens en crue |
| `qin2019geoclaw` | Qin, LeVeque, Motley, GeoClaw sur carte graphique, arXiv:1901.06798, 2019 | lien https://arxiv.org/abs/1901.06798 donné par le relevé, sans lecture | relevé indirect | 3,6 à 6,4 fois plus rapide sur une carte graphique que sur 16 cœurs |
| `popinet2011quadtree` | Popinet, « Quadtree-adaptive tsunami modelling », Ocean Dynamics, 2011 | extraits | relevé indirect | schéma d'Audusse étendu au quadtree adaptatif (Gerris) |
| `popinet2012tohoku` | Popinet, application au Tohoku 2011, NHESS, 2012 | extraits | relevé indirect | résolution adaptée de 250 m à 250 km |
| `popinet2020multilayer` | Popinet, J. Comput. Phys. 418:109609, 2020 ; module multicouche de Basilisk | page du module https://basilisk.fr/src/layered/README (local-models S9) ; résumé hal-02365730 (local-models S10) | source consultée (page du module) ; relevé indirect (article : projection verticale, multigrille, reproductibilité) | modules du Saint-Venant hydrostatique à l'extension non hydrostatique |
| `choi2022funwave` | Choi, Shi, Malej, Smith, Kirby, Grilli, FUNWAVE-TVD, Geosci. Model Dev. 15, 5441-5459, 2022 | https://gmd.copernicus.org/articles/15/5441/2022/ | source consultée | emboîtement par blocs à double sens, sans erreur de masse chiffrée au transfert |
| `comer2017msnflood` | Comer, Olbert, Nash, Hartnett, MSN_Flood, NHESS 17, 205-224, 2017 | https://nhess.copernicus.org/articles/17/205/2017/ (résumé) | source consultée (résumé) ; relevé indirect (extrait du texte intégral sur les erreurs de bord) | cascade 90, 30, 6 et 2 m par mailles fantômes ; sens et perte de masse non dits dans le résumé |
| `tuflow2026manual` | TUFLOW, manuel Classic/HPC 2026.0, page 2D/2D Linking | https://docs.tuflow.com/classic-hpc/manual/2026.0/TwoD2DLinking-2.html | source consultée | domaines multiples de TUFLOW Classic supplantés par le quadtree dans HPC |
| `zijlema2011swash` | Zijlema, Stelling, Smit, SWASH, Coastal Engineering, 2011 | https://swash.sourceforge.io/ (relevé des couplages) ; manuel https://swash.sourceforge.io/online_doc/swashuse/swashuse.html (local-models S11) | relevé indirect (article) ; source consultée (manuel, pour la note sur les modèles locaux) | Saint-Venant étendu au non hydrostatique multicouche ; licence GNU GPL selon le manuel |
| `ma2012nhwave` | Ma, Shi, Kirby, NHWAVE, Ocean Modelling, 2012 | extraits | relevé indirect | Navier-Stokes en coordonnées sigma ; licence non vérifiée |
| `escalante2024vam` | Escalante-Sánchez, Morales-de-Luna, Cantero-Chinchilla, Castro-Orgaz, J. Comput. Phys. 504:112882, 2024 ; et Escalante, Morales de Luna, Castro, Appl. Math. Comput., 2018 | extraits | relevé indirect | modèles VAM de coût comparable à Serre-Green-Naghdi ; version carte graphique de 2018 (local-models S8) |
| `canterochinchilla2020vam` | Cantero-Chinchilla, Bergillos, Gamero, Castro-Orgaz, Cea, Hager, Water 12(11):3232, 2020 | https://www.mdpi.com/2073-4441/12/11/3232 (local-models S7) | source consultée (note sur les modèles locaux) ; relevé indirect (relevé des couplages) | profils, équations et coût qualitatif du VAM ; ruptures de barrage |
| `firdaus2026nonhydro` | Firdaus et Behrens, « Two-Dimensional Locally Adaptive Non-Hydrostatic Extension of Shallow Water Equations », arXiv:2606.27562, juin 2026 | https://arxiv.org/abs/2606.27562 | source consultée | correction non hydrostatique locale par indicateurs, environ 40 % de coût en moins (local-models S13) |
| `perotto2006adaptive` | Perotto, « Adaptive modeling for free-surface flows », ESAIM: M2AN 40(3), 469-499, 2006 | https://www.numdam.org/item/M2AN_2006__40_3_469_0 | source consultée ; relevé indirect (hiérarchie de modèles) | estimateur a posteriori d'erreur de modèle orienté but, choix automatique des zones |
| `micheletti2008mox` | Micheletti et Perotto, rapport MOX 20/2008 | extraits | relevé indirect | adaptation conjointe du modèle et du maillage |
| `wallwork2020goal` | Wallwork et al., SN Applied Sciences, 2020 | extraits | relevé indirect | adaptation métrique de maillage orientée but pour Saint-Venant |
| `flowscience-flow3d` | Flow Science, page « Hybrid shallow water / 3D flow model » de FLOW-3D HYDRO | https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/ | source consultée | blocs Saint-Venant et 3D à double sens (local-models S20) |
| `jazayei2024springbank` | Jazayei, Pilechi, Mohammadian, « Comparative analysis of fully 3D and hybrid 2D/3D simulations in Flow-3D: a case study of Springbank Off-Stream Reservoir, Canada », Canadian Dam Safety Conference, 2024 | https://nrc-publications.canada.ca/eng/view/object/?id=bd4cbb29-268d-409c-bc36-3fdb9ac09341 (résumé) | source consultée (résumé) | comparaison hybride et 3D complet sans chiffres dans le résumé |
| `li2025aquah` | AQUAH, cosigné par Z. Li, arXiv:2508.02936, août 2025 | https://arxiv.org/abs/2508.02936 | source consultée | agent de bout en bout pour un modèle hydrologique, avec rapport PDF |
| `zhang2026agentichecras` | Zhang, Agentic HEC-RAS, licence MIT, 2026, pré-version | https://github.com/Zhonghao1995/Agentic-HEC-RAS et https://glama.ai/mcp/servers/be4q97n2d2 | source consultée | serveur MCP et manifeste de provenance par empreintes, sur un moteur tiers |
| `clbengineering2026rascommander` | CLB Engineering, ras-commander-mcp, licence MIT, 0.4.0 d'octobre 2026 | https://pypi.org/project/ras-commander-mcp/ | source consultée | serveur MCP en lecture seule sur des projets HEC-RAS |
| `hydrata-mcp` | Hydrata MCP Server, licence MIT | https://glama.ai/mcp/servers/l18jgtu6fk | source consultée | outils MCP pour ANUGA en nuage |
| `bonneton2011sgn` | Bonneton et al., J. Comput. Phys. 230, 2011, arXiv:1005.1586 | aucune | relevé indirect | hypothèses de Serre-Green-Naghdi (local-models S4) |
| `ranocha2024sgn` | Ranocha et Ricchiuto, arXiv:2408.02665 | arXiv | source consultée (forme à fond plat seulement) | équations et relaxation hyperbolique de Serre-Green-Naghdi (local-models S5) |
| `macca2025sgn` | Macca, Boscheri, Ricchiuto, arXiv:2510.07539 | aucune | relevé indirect | coût de la forme elliptique (local-models S6) |
| `chanson-undular` | Chanson, page sur le ressaut ondulé | https://staff.civil.uq.edu.au/h.chanson/undular.html | source consultée | ressaut ondulé pour 1 < Fr < 3 (local-models S3) |
| `zenodo2024ressauts` | Jeu de ressauts sur obstacle gaussien, Zenodo 10581318 ; Scientific Data 11:313, 2024, DOI 10.1038/s41597-024-03135-0 | https://zenodo.org/records/10581318 | source consultée (dépôt) ; relevé indirect (article) | mesures de laboratoire publiées en fichiers (local-models S14) |
| `zenodo-vamonos` | Jeu VAMONOS sur déversoirs, Zenodo 5062775 | https://zenodo.org/records/5062775 | source consultée | mesures de laboratoire publiées en fichiers (local-models S15) |
| `zenodo-obstacles` | Jeu d'obstacles en série, Zenodo 16210418 | aucune (d'après l'analyse de conception) | relevé indirect | candidat de mesures (local-models S16) |
| `openfoam2312interfoam` | OpenFOAM, documentation du solveur interFoam, version 2312 | https://doc.openfoam.com/2312/tools/processing/solvers/rtm/multiphase/interFoam/ | source consultée | deux phases, PIMPLE, `p_rgh` (local-models S17) |
| `dualsphysics-sd` | DualSPHysics | https://dual.sphysics.org/ | source consultée | licence LGPL, cartes graphiques (local-models S18) |

---

### 1.8. Références et mesures du corpus de validation

#### `projet2026solutions`

- **Référence** : solutions exactes dérivées par le projet pour trois cas du corpus qui ne viennent pas d'un article : écoulement uniforme sur plan incliné (hauteur normale de Manning), mise au repos d'une lame uniforme par frottement, onde simple lisse sur fond plat avant déferlement. Modules `validation/references/analytic/uniform_flow.py`, `friction_decay.py`, `simple_wave.py`.
- **Statut** : dérivation recoupée. Chaque solution a été redérivée par le contradicteur (autre fournisseur de modèles) à partir des équations, confrontée au module et injectée dans les équations, avec un témoin négatif (`validation/references/residuals/`, 29 décembre 2026).
- **Ce que le projet en tire** : les références des cas `a09`, `a10`, `a12` et `l04`.

#### `projet2026oracle`

- **Référence** : oracle du contradicteur, programme 1D puis 2D écrit d'après les articles (`audusse2004hydrostatic`, `chen2017reconstruction`, `xia2017srm`, `delestre2013swashes`), sans lecture de la fiche de modèle ni du moteur. Sorties : `validation/reports/gates/r0/schema-2d/` et les niveaux d'erreur qui fondent les seuils du corpus.
- **Statut** : dérivation recoupée. Une seconde écriture, faite séparément par le fil science, retrouve ses erreurs à sept chiffres en 1D et à trois chiffres en 2D sur le cas de Thacker ; un code tiers exécuté, d'une autre famille de flux, donne des erreurs voisines sur les ruptures de barrage (rapport sous `validation/reports/gates/r0/code-tiers/`).
- **Ce que le projet en tire** : les niveaux d'erreur attendus à maillage égal, avec leur marge, et les références des cas `l03` et `l05`.

#### `li2022urban`

- **Référence** : Li, Erpicum, Mignot, Archambeau, Pirotton, Dewals, « Laboratory modelling of urban flooding », Scientific Data, 2022, DOI 10.1038/s41597-022-01282-w ; données : Zenodo 5254164, licence CC BY 4.0.
- **Version lue** : notice Zenodo et article en accès ouvert, lus par l'agent du relevé des cas à mesures le 29 décembre 2026 ; les archives de données n'ont pas encore été ouvertes.
- **Statut** : source consultée (notice et article) ; relevé indirect pour le contenu des archives.
- **Ce que le projet en tire** : le cas `m02` (écoulement permanent dans un réseau de rues ; hauteurs à 1 mm près, débits à 0,5 % près selon l'article).

#### `biscarini2016malpasset`

- **Référence** : Biscarini et al., Water 8(11), 545, 2016, https://www.mdpi.com/2073-4441/8/11/545, licence CC BY 4.0. Titre non recopié dans les relevés.
- **Version lue** : tableaux 2 à 4 de la page de l'éditeur, extraits par programme par le fil des données le 29 décembre 2026.
- **Statut** : source consultée pour les valeurs publiées ; les droits et l'incertitude des relevés d'origine sont inconnus.
- **Ce que le projet en tire** : les mesures du cas `m04` (laisses de crue, sondes de la maquette, transformateurs).

#### `qiao2022malpasset`

- **Référence** : Qiao et al., Water 14(17), 2671, 2022, https://www.mdpi.com/2073-4441/14/17/2671, licence CC BY 4.0. Titre non recopié dans les relevés.
- **Version lue** : tableau 1 de la page de l'éditeur, extrait par programme par le fil des données le 29 décembre 2026.
- **Statut** : source consultée.
- **Ce que le projet en tire** : les coordonnées des sondes du cas `m04`.

---

## Partie 2. Affirmations du schéma 2D

Chaque ligne donne le statut de l'affirmation, la ou les clés de la partie 1, l'emplacement dans la version lue, et une remarque. « RELECTURE » désigne la relecture contradictoire du lot R-A1 et « LECTURES » la note de provenance des formules de l'oracle 1D, toutes deux écrites par le contradicteur le 29 décembre 2026 ; leurs programmes de contrôle et leurs sorties constituent l'essai du contradicteur du 29 décembre 2026, à verser sous `validation/reports/gates/r0/`.

### 2.1. Reconstruction, équilibre et condition de pas

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| Reconstruction d'Audusse d'ordre 1 : `z_{i+1/2} = max(z_i, z_{i+1})`, `h_{i+1/2-} = max(0, h_i + z_i - z_{i+1/2})`, `h_{i+1/2+} = max(0, h_{i+1} + z_{i+1} - z_{i+1/2})`, états `(h_{i+1/2-}, h_{i+1/2-} u_i)` et `(h_{i+1/2+}, h_{i+1/2+} u_{i+1})` | source consultée | `audusse2004hydrostatic` | prépublication éq. (2.8), (2.9), (2.12), (2.13) ; version publiée éq. (2.9), (2.12), (2.13) | Lue dans les deux versions. |
| Flux corrigés : `F_l = F(U-, U+) + (0, g/2 h_i^2 - g/2 h_{i+1/2-}^2)`, `F_r = F(U-, U+) + (0, g/2 h_{i+1}^2 - g/2 h_{i+1/2+}^2)` ; mise à jour `dx dU_i/dt + F_l(i+1/2) - F_r(i-1/2) = 0`, puis Euler explicite | source consultée | `audusse2004hydrostatic` | prépublication éq. (2.14) à (2.16) ; version publiée éq. (2.14) à (2.16) et (2.28) | |
| La cote d'interface centrée « n'est pas stable » | source consultée | `audusse2004hydrostatic` | prépublication, phrase qui suit (2.16) | |
| Écriture commune `d = z_D - z_G`, `m_G = max(0, d)`, `m_D = max(0, -d)`, `h*_{G,D} = max(0, h_{G,D} - m_{G,D})`, identique à la reconstruction d'Audusse | dérivation recoupée | `audusse2004hydrostatic`, `chen2017reconstruction` | Audusse version publiée (2.9), (2.13) ; Chen et Noelle version publiée (3.36) | Dérivée dans LECTURES ; identité confirmée dans RELECTURE (note 3.1). |
| Théorème 2.1 : si le flux homogène est consistant, préserve la positivité de h et vérifie une inégalité d'entropie dans la maille, le schéma préserve la positivité, le lac au repos, est consistant et vérifie une inégalité d'entropie semi-discrète | source consultée | `audusse2004hydrostatic` | prépublication, théorème 2.1, section 2.1 | Numéro dans la version publiée non relevé par le contradicteur. |
| Le schéma totalement discret ne vérifie pas d'inégalité d'entropie discrète (contre-exemple `h + z` et `u` constants, `u` non nul) ; pas d'instabilité observée tant que h reste positif | source consultée | `audusse2004hydrostatic` | prépublication, section 2.2, avant la proposition 2.2 | |
| Chen et Noelle : positivité semi-discrète si le schéma homogène la garde, équilibre du lac au repos avec fronts secs, entropie semi-discrète si le flux de masse au front vérifie `F^h(h, hu, 0, 0) - hu >= 0` et `hu - F^h(0, 0, h, hu) >= 0`, vérifié par le HLL à vitesses bornées par zéro | source consultée | `chen2017reconstruction` | IGPM 440 : théorèmes 4.2, 4.5, 4.8, éq. (4.43), remarque 4.9 ; version publiée : théorèmes 4.1, 4.3, 4.6, condition (2.21) | |
| Condition de CFL par interface sans facteur 1/2 : si le flux homogène est positif par interface sous `sigma(U_i, U_{i+1}) dt <= min(dx_i, dx_{i+1})`, le schéma hydrostatique l'est sous `sigma(U_{i+1/2-}, U_{i+1/2+}) dt <= min(dx_i, dx_{i+1})`, vitesse évaluée sur les états reconstruits ; condition « pas plus restrictive » que celle du solveur homogène | source consultée | `audusse2004hydrostatic` | proposition 2.2 : prépublication éq. (2.29) à (2.32), version publiée éq. (2.29) à (2.33) | Le facteur 1/2 dépend de la façon dont le flux est positif ; il n'est pas dans l'énoncé d'ordre 1. |
| Le passage de la positivité par interface à la positivité de la maille donne `sigma dt <= dx/2` en 1D, et `dt (a/dx + b/dy) <= 1/2` en 2D cartésien pour un flux seulement positif par interface (soit `dt = 0,25 dx / max(a, b)` dans le pire cas) | hypothèse | `audusse2004hydrostatic` | relevé du schéma 2D, remarque après la section 1 et conclusion de la section 2, point 3 | Déduction de l'agent, non publiée sous cette forme ; pour le HLL du projet, la ligne D1 ci-dessous établit que 0,5 suffit avec les vitesses de face. |
| Ordre 2 : positivité sous une demi-condition CFL ; reconstruction de h et de `h + z`, seul choix qui préserve le lac au repos avec rive sèche | source consultée | `audusse2004hydrostatic` | prépublication, preuve du théorème 3.1, section 3, figure 1 | |
| Extension 2D : flux normal 1D par arête ; le schéma 2D préserve le lac et la positivité si le solveur 1D le fait ; aucune condition de CFL 2D énoncée | source consultée | `audusse2004hydrostatic` | prépublication, section 4.2 | |
| Les preuves de positivité 2D consultées écrivent la condition en somme sur les directions : `dt/dx \|\|(\|u\| + c)\|\| + dt/dy \|\|(\|v\| + c)\|\| <= w_1` ; et sur maillage non structuré `dt max \|lambda±\| \|l_ij\| / \|T_ij\| <= 1/2` | source consultée | `xing2010positivity`, `berthon2012upwind` | XZS proposition 5.1, éq. (5.8) ; Berthon et Foucher (PDF `upwind_hydro.pdf`) théorème 4, éq. (5.12), (5.13), condition 1D éq. (2.11) | |
| FullSWOF : `dt = C dx / sup(\|u\| + sqrt(g h))`, C = 1 (1D, ordre 1), 0,5 (1D, ordre 2), 0,5 (2D, ordre 1), 0,25 (2D, ordre 2) | source consultée | `delestre2014fullswof`, `fullswof2012arxiv` | 2014 v3 section 4.2, éq. (12) ; 2012 section III.3, éq. (18) | |
| Conventions de pas des codes : SERGHEI et TRITON maximum directionnel, CFL <= 0,5 ; LISFLOOD-FP FV1 Courant 0,5, DG2 0,33 ; Xia et al. `dt = CFL min(d_i / (\|u_i\| + c_i))` avec d_i distance centre-arête, CFL = 1 ; WarpFlow somme des vitesses sortantes plus `sqrt(2) c`, CFL 0,95 ; DiffSWE2d somme sur les directions | source consultée | `caviedes2023serghei`, `moraleshernandez2021triton`, `shaw2021lisflood`, `xia2017srm`, `xia2018friction`, `backhaus2026warpflow`, `xu2026diffswe` | SERGHEI éq. (4) ; TRITON section 2 ; LISFLOOD-FP 8.0 sections 2.1 et 2.2 ; Xia 2017 éq. (42) ; Xia et Liang 2018 éq. (40) ; WarpFlow éq. (25) ; DiffSWE2d section 2.2 | SERGHEI emploie les vitesses aux mailles et non aux interfaces. |
| Limite CFL 1/2 en 2D non fractionné pour les faces intérieures HLL : avec `lambda` majorant des vitesses d'onde réellement utilisées aux faces au pas courant, `dt = 0,5 min(dx, dy) / lambda` garantit `h >= 0` en arithmétique exacte, zéro possible (D1b) ; les coefficients de sortie se bornent face par face, côtés occultés mis à zéro (D1a) ; quatre voisines sèches donnent exactement `h' = 0` à CFL 0,5 (D1c) ; un pas calculé aux centres avec le coefficient 1 devant la célérité donne `h' = -h/3` avec les vitesses de lit sec (D1d) ; pour tout CFL supérieur à 0,5, quatre voisines de hauteur `eps h` donnent `h'/h = 1 - 2 CFL (1 - eps)`, négatif pour `eps` assez petit | dérivation recoupée | `audusse2004hydrostatic`, `chen2017reconstruction` | RELECTURE, énoncés D1a à D1d et section « D1 et note 3.2, 3.3 et 3.7 » | Dérivée par le projet ; contrôlée par 60 000 tirages par mode (fond plat, relief tronqué, min/max simple, vitesses de lit sec) et par optimisation différentielle ; relue par le contradicteur : D1a et D1b « à corriger » (énoncer les bornes sur les faces actives), D1c et D1d confirmés. La fiche 2D, section 5.6, explicite les branches sèches et recalcule le majorant au pas courant. Les mesures sont conservées sous `validation/reports/gates/r0/schema-2d/relecture-equations/`. |
| Pour les seuls états de bord admis, la sortie de masse est au plus `h_i (a + un_i)/2`. Ce majorant complète la preuve HLL aux bords ouverts avec `C <= 1` en nombres réels | hypothèse | aucune | [Fiche 2D](models/shallow-water-2d.md), sections 5.6 et 6.1 | Dérivation du projet, relecture indépendante en attente. [Contre-exemple au contrôle de la face seule et tirages](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). |
| À un bord ouvert, la correction de pente `g h_i max(0, min(d, h_i - h_j + d))` conserve le repos et prolonge la force de pente à hauteur uniforme active sur un plan pour des traces compatibles | hypothèse | aucune | [Fiche 2D](models/shallow-water-2d.md), section 6.2 | Fermeture proposée par le projet et [testée avec deux témoins négatifs](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). Elle ne vient pas de l'article de Xia et al. |
| Un majorant valable aux centres est `max(\|u_n\| + 2 sqrt(g h))` sur les deux directions, états de bord et vitesses après la garde sèche inclus | hypothèse | aucune | RELECTURE, section D1 | Dérivé par le contradicteur seul à partir de `h* <= h`, non recontrôlé par le projet. |
| Recommandation du relevé : `dt = CFL / max_i((\|u_i\| + c_i)/dx + (\|v_i\| + c_i)/dy)` avec CFL = 0,5, plus un essai de positivité au front sec à CFL 0,5 et 0,9 | hypothèse | aucune | relevé du schéma 2D, conclusion de la section 2, point 5 | Recommandation initiale écartée. D1d exclut le coefficient 1 pour les ondes de lit sec à `2c`. La décision 0010 choisit d'autres ondes et la somme des maxima directionnels. |

### 2.2. Fraction de gravité captée sur pente uniforme

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| Avec `r = dx \|z_x\| / h` (soit `beta = 1/r` chez Chen et Noelle), la fraction captée vaut `1 - r/2` pour `r <= 1` pour les trois reconstructions (Audusse, Morales de Luna, Chen et Noelle) ; pour `r > 1`, `1/(2r)` (Audusse), `1/2` (Morales de Luna), `1 - 1/(2r)` (Chen et Noelle) | source consultée et dérivation recoupée | `chen2017reconstruction`, `audusse2004hydrostatic`, `moralesdeluna2013reliability` | IGPM 440, section 5.2, éq. (5.5) à (5.8), figure 6 ; version publiée lue au chapitre de l'écoulement sur pente, section 5.3 et figures 5 à 7 ; RELECTURE D2a, D2b et section D2 | Source consultée : résultat publié par Chen et Noelle. Dérivation recoupée : obtenue indépendamment par les essais du projet, puis confirmée par calcul symbolique du contradicteur à partir d'Audusse (2.9), (2.13), (2.14) et de Chen et Noelle (2.15) à (2.18). La valeur `1/2` de Morales de Luna au-delà de `r = 1` est aussi recalculée par le contradicteur. |
| Delestre et al. ne donnent que le critère qualitatif de non-validité (`dz >= h_{i+1/2-} >= 0` ou `-dz >= h_{i+1/2+} >= 0`) ; défaut particulièrement visible à l'ordre 1, encore présent à l'ordre 2, aucune erreur chiffrée ; domaine estimé `h* <= \|alpha\| dx` | source consultée | `delestre2012limitation` | proposition 2.1, éq. (9) ; section 3, figure 2 ; conclusion | |
| À débit uniforme entretenu par le frottement de Manning, la vitesse discrète vaut `sqrt(f)` fois la vitesse normale ; écarts `-5,131670 %` à `r = 0,2` (les deux), `-29,289322 %` à `r = 1`, et à `r = 10` `-77,639320 %` (Audusse) et `-2,532057 %` (Chen et Noelle) | dérivation recoupée | `audusse2004hydrostatic`, `chen2017reconstruction` | RELECTURE D2c et section D2, « Manning » | Confirmée par le bilan discret du contradicteur, y compris au point fixe du pas fractionné. |
| Les corrections d'Audusse ne prennent pas « toute » la pente en compte : à `d = h`, elles apportent seulement `g h d / 2` | dérivation recoupée | `audusse2004hydrostatic` | RELECTURE, note 3.4 | Correction d'une phrase de la note de schéma du projet. |
| La SRM de Xia et al. capte toute la gravité à hauteur uniforme active sur un plan, aux faces intérieures (`0 < r <= 1`) : `db = 0`, `w_L = w_i + (b_{i+1} - b_i)`, `h_L = h_i`, source `g h_i (b_i - b_{i+1})`, sans écart de pression dans le flux | dérivation recoupée | `xia2017srm`, `xia2017these` | Xia 2017 éq. (24) à (34) ; thèse éq. (4.23) à (4.41) ; RELECTURE, section D2, « Question ouverte » | Ce n'est pas une phrase des auteurs. Déduction de l'agent du relevé à partir des éq. (24) et (32), recoupée par le calcul du contradicteur sur les mêmes formules. Les auteurs écrivent seulement que la SRM « préserve la pente d'origine quand c'est nécessaire » (section 4.2, source consultée) et le montrent sur l'écoulement uniforme sur pente (section 5.1, figure 5). Le contradicteur ajoute que pour `r > 1` avec `h < eps_h`, la branche à voisine sèche peut ramener la force formelle à `g h^2`. |
| Formules de la SRM : `w_L = w_i + max(0, min(b_{i+1} - b_i - db, w_{i+1} - w_i))`, `w_R` symétrique, `b_f = max(b_L, b_R)`, `h_{L,R} = max(0, w_{L,R} - b_f)`, source `(1/Omega) sum (g/2)(h_i + h_{L,k})(b_i - bbar_{f,k}) n_k l_k`, modification locale du fond avec `eps_h = 1e-10 m` | source consultée | `xia2017srm`, `xia2018friction`, `xia2017these` | Xia 2017 éq. (24) à (34) ; Xia et Liang 2018 éq. (10) à (18) ; thèse éq. (4.23) à (4.41) | Le signe de l'éq. (29) est perdu dans le PDF de 2017 et lisible dans 2018, éq. (15). |
| La SRM garde un lac au repos exact avec rive, et des hauteurs de face bornées par les hauteurs de maille ; avec le HLL du projet, D1 donne la non-négativité aux mailles intérieures | source consultée et dérivation recoupée | `xia2017srm` | Xia 2017 section 4.2 ; RELECTURE, section D2 | Lac au repos : affirmation des auteurs. Bornes et combinaison avec D1 : calcul du contradicteur sur les formules. Des oscillations en transitoire sont signalées par `lu2018comment` et discutées dans `xia2018reply`. |
| Autres pistes : source centrée seule (fraction 1, lac au repos faux sur trois mailles mouillées) ; Berthon et Foucher (fraction 1 en branche strictement amont, `61/64` dans un exemple avec Rusanov) ; Morales de Luna et al. avec Roe à source décentrée (fraction 1, hauteur `-0,5` dans un contre-exemple à CFL 0,5) ; Bouchut et Morales de Luna (fraction 1 en supercritique, `0,976988739` et `1,330232166` dans deux exemples subsoniques) | hypothèse | `berthon2012upwind`, `moralesdeluna2013reliability`, `bouchut2010subsonic` | RELECTURE, section D2, « Question ouverte » | Calculs du contradicteur seul sur des formules lues à la source (PDF `hydrostatic_upwind.pdf`, arXiv:1210.6265, copie d'auteur de `subsonic.pdf`), non recoupés par le projet. Berthon et Foucher retrouvent le bon comportement sur l'essai de Delestre (figures 12 et 13 du PDF `upwind_hydro.pdf`, source consultée), sans fraction calculée. |

### 2.3. Flux HLL et HLLC, vitesses d'onde

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| Formulation HLLC reprise par Xia et al. : quatre régions ; flux intermédiaires `f*_L = (f*_1, f*_2, v_L f*_1)`, `f*_R = (f*_1, f*_2, v_R f*_1)` avec le flux HLL ; vitesse de contact `S_M` | source consultée | `xia2017srm`, `xia2017these`, `liang2004quadtree` | Xia 2017 annexe A1, éq. (A1) à (A3), (A8) ; thèse (4.31) à (4.38) ; Liang et al. (11) à (17) | Le livre de Toro (`toro2001shock`), auquel renvoient Xia et al., n'a pas été ouvert. |
| Vitesses d'onde de Xia et al. (donc HiPIMS) : lit mouillé `S_L = min(u_L - c_L, u* - c*)`, `S_R = max(u_R + c_R, u* + c*)` ; lit sec `S_L = u_R - 2 c_R` ou `S_R = u_L + 2 c_L` ; états étoilés par l'approximation à deux détentes | source consultée | `xia2017srm`, `lai2012dg` | Xia 2017 éq. (A4) à (A7) ; Lai éq. (4.17), (4.20), (4.21) | Ce ne sont pas les vitesses d'Einfeldt. |
| HLL de FullSWOF : `c_1 = inf(u - c)`, `c_2 = sup(u + c)` sur les deux états, sans estimation d'Einfeldt ni bornage par zéro écrit ; vitesse transverse décentrée selon le signe de `u_L + u_R` en 2D | source consultée | `delestre2014fullswof` | section 4.2, éq. (11) ; fin de la section 4 | |
| Chen et Noelle bornent les vitesses HLL par zéro : `s- = min(u- - a-, u+ - a-, 0)`, `s+ = max(u- + a-, u+ + a+, 0)` | source consultée | `chen2017reconstruction` | IGPM 440, remarque 4.9, éq. (4.60), (4.61) ; version publiée éq. (2.19), (2.20) | |
| Aucune source ouverte n'emploie les vitesses d'Einfeldt (moyennes de Roe) au front sec ; les vitesses d'onde de LISFLOOD-FP et de DiffSWE2d ne sont pas écrites dans les textes lus | source consultée (pour ce qui est écrit) ; hypothèse (pour le reste) | `xia2017srm`, `delestre2014fullswof`, `chen2017reconstruction`, `shaw2021lisflood`, `xu2026diffswe` | relevé du schéma 2D, section 3 | L'absence de résultat n'est pas une preuve d'absence. |
| Identités du HLLC du projet : `U_HLL = (S_D U_D - S_G U_G - F_D + F_G)/(S_D - S_G)` ; `h_HLL = (A + B)/(S_D - S_G)` et `F_1 = (S_D A + S_G B)/(S_D - S_G)` avec `A = h*_G (u_G - S_G)`, `B = h*_D (S_D - u_D)` ; `S* = F_1 / h_HLL` ; flux tangentiel égal au débit massique multiplié par la vitesse tangentielle du donneur ; flux nul pour deux états secs | dérivation recoupée | `xia2017these`, `liang2004quadtree` | RELECTURE D4, notes 3.2 et 3.3 | Confirmées par identités et tests du contradicteur. |
| Les vitesses min/max du flux du projet ne sont pas des bornes des ondes exactes : pour `g = 1`, `h*_G = 1`, `h*_D = 0,01`, `u_G = u_D = 0`, le choc droit va à `1,245271284` pour `S_D = 1` ; la preuve D1 reste valable car elle utilise les vitesses locales `u ± c` | hypothèse | aucune | RELECTURE, note 3.2 et section « Flux, contact et ondes » | Contre-exemple chiffré du contradicteur seul, non recontrôlé par le projet. |
| Avec reconstruction hydrostatique, marche de fond plus haute que la surface aval et régime fluvial, le flux de masse HLLC vaut `(1/3) hu_L + (2/3) h_L sqrt(g h_L)` (effet de chute d'eau) | source consultée | `xia2017srm` | annexe A1, fin | |
| HLLC n'est pas le choix le plus courant des codes récents : seuls HiPIMS et DiffSWE2d l'emploient parmi les codes lus ; LISFLOOD-FP FV1 et FullSWOF emploient HLL, SERGHEI et TRITON le Roe augmenté, WarpFlow, Inunda, RIM2D et ACC n'ont pas de solveur de Riemann | source consultée | `xia2017srm`, `xia2019hipims`, `xu2026diffswe`, `shaw2021lisflood`, `rehman2026lisflood83`, `delestre2014fullswof`, `caviedes2023serghei`, `moraleshernandez2021triton`, `backhaus2026warpflow`, `li2026inunda`, `rim2d2024frontiers` | relevé du schéma 2D, table des codes de la section 3 | Constat limité aux codes lus. |

### 2.4. Frottement

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| Frottement implicite en solution fermée : avec `m = q^n + dt A` et `tau = dt g n^2 (h^n)^{-7/3}`, `q^{n+1} = m (sqrt(1 + 4 tau \|m\|) - 1) / (2 tau \|m\|)`, écrit composante par composante ; `q^{n+1} = m` si le terme est inférieur à 1e-10 ; limite `dt -> infini` égale à l'équilibre pente et frottement | source consultée | `xia2018friction` | section 3.3, éq. (21) à (37), dont (34) ; section 3.4 | L'écoulement peut s'inverser en un pas par rapport à `q^n`, ce que les auteurs jugent physique. |
| Le facteur `k = 2 / (1 + sqrt(1 + 4 a R))`, avec `a = dt g n^2 / h^(7/3)` et `R = \|\|q°\|\|`, annule le résidu implicite en dimension 1 ou 2, est dans `]0, 1]` et garde la direction de `m` : pas d'inversion par rapport à `m` | dérivation recoupée | `xia2018friction` | RELECTURE D3 et note 3.6 | Déduction de l'éq. (34) dans le relevé, résidu nul vérifié par SymPy par le contradicteur pour `h > 0`, `dt >= 0`. |
| Frottement semi-implicite de FullSWOF (Bristeau et Coussin) : `q^{n+1} = q* / (1 + g n^2 dt \|q^n\| / ((h^n)^{4/3} h^{n+1}))` en Manning, forme analogue en Darcy-Weisbach ; facteur dans `]0, 1]` | source consultée (formule) ; hypothèse (non-inversion, déduction immédiate de l'agent) | `delestre2014fullswof`, `fullswof2012arxiv`, `bristeau2001rr4282` | 2014 section 4.3.2 ; 2012 éq. (14) | Le rapport INRIA d'origine n'a pas été lu. |
| L'« ancien implicite » et le fractionnement de Liang et Marche donnent une vitesse d'équilibre fausse ; le bornage relaxe vers zéro au lieu de l'équilibre ; Newton-Raphson de Xia 2017 en 2 à 3 itérations, moins de 10 % du temps des flux | source consultée | `xia2017srm`, `xia2018friction`, `liang2009marche`, `song2011friction`, `burguete2008friction` | Xia 2017 éq. (13) à (17), section 3, section 4.3, éq. (35) à (41) ; Xia et Liang 2018 section 1 | Le « 2 » du dénominateur de Liang et Marche est lu dans un PDF aux signes altérés. Les articles cités n'ont pas été lus (relevé indirect pour leur contenu propre). |
| LISFLOOD-FP FV1 emploie un frottement de Manning implicite, formule non donnée ; WarpFlow un semi-implicite aux faces avec plancher de hauteur de frottement de 1e-3 m ; SERGHEI attribue des écarts en régime fluvial à la discrétisation décentrée du frottement | source consultée | `rehman2026lisflood83`, `backhaus2026warpflow`, `caviedes2023serghei` | 8.3 section 2.4 ; WarpFlow section 2.4 ; SERGHEI sections 2 et 4.1 | |
| Le DG2 sur carte graphique perd en compétitivité sur bassin avec ruissellement à cause d'une restriction de pas liée au frottement sur lames minces, à lever par un frottement de type Xia et Liang (2018) | source consultée | `shaw2021lisflood` | résumé, conclusion | |

### 2.5. Convergence attendue

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| En norme L1, ordre 1 sur les ondes vraiment non linéaires (chocs) ; `p/(p+1)` sur un contact mobile avec diffusion numérique non nulle pour un schéma d'ordre p, donc 1/2 à l'ordre 1 ; taux mesurés de 0,49 à 0,515 (N = 41 à 321, CFL 0,8) ; coin : ordre 1 en L1, 1/2 en L-infini | source consultée | `banks2008convergence` | résumé, section 2, table 1, annexe A | |
| Saint-Venant 1D : champs `u ± c` vraiment non linéaires ; en 2D s'ajoute le champ `u` linéairement dégénéré (vitesse transverse, traceur) | hypothèse | `delestre2014fullswof` | FullSWOF section 4 (trois valeurs propres en 2D) | Partiellement consulté : le caractère des champs n'a pas été vérifié à la source. |
| Conséquence pour les essais : taux L1 proche de 1 sur h en 1D (Stoker, Ritter) ; taux asymptotique 1/2 pour un cisaillement ou un traceur en mouvement avec diffusion numérique non nulle en 2D avec HLL et HLLC d'ordre 1 | hypothèse | `banks2008convergence` | relevé du schéma 2D, section 8 | Déduction de l'agent. |
| SERGHEI publie pour Ritter `L1(h) = 0,00396 m` à 1000 cellules et `0,00068 m` à 10 000, taux 0,6 puis 0,76, en norme non pondérée par la taille de maille | source consultée | `caviedes2023serghei` | table 3, éq. (A3) | Conversion de convention nécessaire avant comparaison. |

### 2.6. Simple précision

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| La parade publiée à la perte de précision en simple est le choix de la variable conservée (écart à une cote de référence), pas le passage en double | source consultée | `brodtkorb2019precision` | section 3, éq. (22) | |
| La simple précision viole la conservation de la masse au niveau de l'arrondi, même sur fond plat ; avec sec et bathymétrie variable, l'erreur du schéma domine | source consultée | `brodtkorbsdgpu` | section 5.1, figure 9 | |
| « single precision hardware is sufficiently accurate for real-world simulations » | relevé indirect | `brodtkorb2012single` | notice SINTEF | |
| LISFLOOD-FP 8.3 : le FV1 CUDA en simple précision donne la même profondeur que le CPU sur 99,3 % des cellules retenues de l'Alzette (24 sorties horaires, plus de 1 cm d'eau dans au moins un calcul), RMSE 0,09 mm, écart maximal 5 mm ; vérifié contre le FV1 CPU double de 8.0 sur l'essai EA 4 | source consultée | `rehman2026lisflood83` | section 4, dont §4.3 et table 7 pour l'Alzette | |
| WarpFlow : cœur en float32, float16 pour le stockage de diagnostics seulement ; les termes de flux et de frottement ne tolèrent pas la demi-précision ; une demande de double est rétrogradée sur GPU | source consultée | `backhaus2026warpflow` | section 3 | |
| Codes en double précision : SERGHEI (« All results ... double-precision arithmetic ») et LISFLOOD-FP 8.0 (« configured with double precision for all calculations ») | source consultée | `caviedes2023serghei`, `shaw2021lisflood` | SERGHEI section 2 ; LISFLOOD-FP 8.0 | |
| La parade « différences de fond par face précalculées » | hypothèse | aucune | relevé du schéma 2D, section 11 | Aucune source trouvée ; Xia et al. précalculent les cotes de fond aux faces pour une autre raison (coût, éq. 26). |
| L'ulp de float32 vaut environ 3e-5 m à 256 m d'altitude, ordre du seuil de sec ; un essai de lac au repos à grande altitude en float32 est nécessaire | hypothèse | aucune | relevé du schéma 2D, section 11 | Calcul et recommandation de l'agent. |

### 2.7. Performance publiée des codes sur carte graphique

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| LISFLOOD-FP 8.3 FV1 (HLL) : Alzette (juillet 2021) à 10 m, 2440 x 4362 = 10 643 280 mailles dont 4 677 444 dans le bassin (soit 56 % de mailles NoData), 24 h simulées en 9,4 min sur une A100 (105 min en 8.2), 182 412 pas, simple précision ; M1 Max 33 min ; essai EA 4 : 4950 millions de mises à jour par seconde à 8 millions de mailles (A100), 1740 millions (M1 Max) | source consultée | `rehman2026lisflood83` | résumé, section 2.4, section 4 | Seul résultat publié lu qui atteint dix millions de mailles et 24 h en moins de 15 min avec un schéma de Godunov. |
| Débits déduits pour LISFLOOD-FP 8.3 : environ 3,4e9 mises à jour par seconde en comptant toutes les mailles, 1,5e9 en ne comptant que le bassin ; le cap CAP-1 demande environ 2,0e9 mises à jour par seconde sur des mailles toutes actives avec un pas moyen de 0,47 s | hypothèse | `rehman2026lisflood83` | relevé du schéma 2D, section 10, « Lecture pour CAP-1 » | Calcul de l'agent à partir des chiffres publiés. |
| WarpFlow v1.0 : Dresde, pluie centennale d'une heure, fenêtre de 2 h, 2 m, environ 1,66e8 mailles dont 9,1e7 de terrain, environ 14,4 min sur une RTX 4080 (15,4 h sur 24 fils CPU) ; 5 m en 51,68 s ; débit cœur 6,22 Gcells/s (dense) et 6,11 Gcells/s (tuiles) sur 99 959 004 mailles mouillées à pas fixe ; simple précision, tuiles sèches sautées, schéma non capteur de chocs | source consultée | `backhaus2026warpflow` | résumé, section 2.4, section 3, section 6.2, table 10 | Prépublication non encore relue par les pairs ; un rapporteur demande la comparaison à ACC et à un FV1 capteur de chocs, l'autre note l'absence de validation sur observations urbaines. |
| SERGHEI-SWE v1.0 : double précision ; Malpasset à 10 m, une A100 environ 6,5 fois un nœud CPU de JUWELS, RTX 3070 2,2 fois ; rupture circulaire à 64, 256 et 552 millions de mailles, 552 millions en 95,4 s sur 128 cartes graphiques, bonne mise à l'échelle forte jusqu'à 64 A100 pour 256 millions ; pas de débit en mailles par seconde publié | source consultée | `caviedes2023serghei` | sections 2 et 7 | |
| TRITON : Harvey à 10 m, environ 68 millions de mailles, 10 jours en moins de 30 min sur plusieurs V100 de Summit ; précision non indiquée ; valeurs de la métrique BLUPS non lues dans le texte | source consultée | `moraleshernandez2021triton` | section 2 et essais | |
| LISFLOOD-FP 8.0 : double précision, V100, GPU 2,5 à 4 fois 16 cœurs CPU au-delà d'un million d'éléments | source consultée | `shaw2021lisflood` | sections 1, 2.2, 3 | |
| HiPIMS : Eden à 5 m, 100 millions de mailles, 96 h en 37,5 h sur 8 Tesla K80 ; à 10 m, 25 millions de mailles en 4,5 h ; précision non relevée | source consultée | `xia2019hipims` | section 5.3, table 5 | |
| Inunda (inertie locale) : 1,2 million de mailles à 10 m, 6 jours, 949 079 pas en 254 s sur A100 (environ 3700 pas par seconde, soit environ 4,5e9 mises à jour par seconde) ; Blackwell 3,1 fois l'A100 ; précision non indiquée | source consultée (chiffres publiés) ; hypothèse (débit en mises à jour, calcul de l'agent) | `li2026inunda` | sections 2 et 3 | |
| RIM2D (inertie locale) : Tesla P100, plus de 100 fois plus rapide que le temps réel sur environ 26 km² et plus d'un million de mailles | source consultée | `rim2d2024frontiers` | texte de l'article | |
| LISFLOOD-FP 8.2 : grille uniforme de départ jusqu'à 16,8 millions de mailles sur A100 80 Go, accélérations de 1,2 à 4,5 par l'adaptation ; temps absolus non relevés | source consultée | `chowdhury2025lisflood82` | article GMD | |
| Coût et gain chiffrés d'un MUSCL-FV2 sur carte graphique | hypothèse | aucune | relevé du schéma 2D, section 12 | Non trouvé dans les sources lues ; 8.3 cite FV2 sans chiffre. DG2 « 4 à 12 fois plus lent par élément » qu'un FV1 : relevé indirect (`kesserwani2020sharifian`, cité par `shaw2021lisflood`). |

### 2.8. Licences des codes tiers

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| SERGHEI-SWE : BSD 3 clauses | source consultée | `serghei2025code`, `caviedes2023serghei` | fichier LICENSE ; disponibilité du code de l'article | Les archives Zenodo portent « other-open », le fichier LICENSE fait foi. |
| TRITON : BSD 3 clauses | source consultée | `triton2026code` | fichier LICENSE de 2.1.1 | Le relevé du schéma 2D ne l'avait qu'en relevé indirect (table 1 de SERGHEI). |
| LISFLOOD-FP : GPL v3 selon les articles 8.0 et 8.3 ; GPL-2.0 selon les métadonnées Zenodo de 8.3 ; BSD selon la table 1 de SERGHEI | source consultée (articles et métadonnées) ; relevé indirect (table de SERGHEI) | `shaw2021lisflood`, `rehman2026lisflood83`, `lisfloodfp2026zenodo`, `caviedes2023serghei` | 8.0 ; 8.3 disponibilité du code ; notice Zenodo 13121119 | Contradiction non résolue : le fichier LICENSE n'a pas été lu. |
| TELEMAC-MASCARET : GPL v3 | source consultée | `telemac2026code` | LICENSE.txt de v9.1.2 | |
| ANUGA : Apache 2.0 | source consultée | `anuga2026code` | LICENSE.txt de 4.2.0 | |
| GeoClaw : BSD 3 clauses | source consultée | `clawpack2026geoclaw` | LICENSE de v5.15.0 | Le relevé des couplages l'avait en « licence non vérifiée ». |
| Basilisk : GPL v3 | source consultée | `basilisksdcode` | `src/COPYING` | Le relevé des couplages l'avait en « licence non vérifiée » ; la note sur les modèles locaux garde la licence de Basilisk en question ouverte (L9). |
| FullSWOF : CeCILL-V2 | source consultée (article) | `delestre2014fullswof` | section 5 | Fichier LICENSE non lu (sources officielles inaccessibles). |
| WarpFlow : AGPL v3 | source consultée | `backhaus2026warpflow` | disponibilité du code | |
| SWASHES (paquet PyPI) : CECILL-2.0 déclarée | source consultée (métadonnées) | `swashes2025pypi` | métadonnées PyPI | |
| DiffSWE2d, Inunda, HiPIMS, RIM2D : licence non relevée | hypothèse | `xu2026diffswe`, `li2026inunda`, `xia2019hipims`, `rim2d2024frontiers` | | Rien n'a été lu sur leur licence. |
| Iber : aucune licence de code ouverte trouvée | relevé indirect | `iber-sd` | recherche web | |

### 2.9. Cas de validation

| Affirmation | Statut | Clé(s) | Emplacement | Remarque |
|---|---|---|---|---|
| Liste exacte des solutions de SWASHES v7 (bosses, MacDonald et variantes, ruptures de Stoker, Ritter et Dressler, oscillations de Thacker et de Sampson) ; Dressler est une solution approchée au premier ordre | source consultée | `delestre2013swashes` | tables 1 et 3, titres de section, section 4.1.3 | |
| Paramètres de Stoker et Ritter : `h_L = 0,005 m` sur [0, 10] m, rupture à 5 m, comparaison à 6 s, `h_R = 0,001 m` puis 0 | source consultée | `delestre2013swashes` | sections 4.1.1 et 4.1.2 | Lus par le contradicteur (LECTURES). |
| Plan incliné de Chen et Noelle : `z = -alpha x / 100` sur [0, 3] m, `u = 0,5` m/s, 50 mailles, t = 10 s ; `h = 0,02` m avec alpha de 16 à 21 (rapport), variante mince `h0 = 0,004` m (version publiée) | source consultée | `chen2017reconstruction` | IGPM 440 section 5, éq. (5.1), (5.2) ; version publiée section 5.3, figure 7 | |
| Plan incliné de Delestre et al. : L = 10 m, `h0 = 0,02` m, `q0 = 0,01` m²/s, `dx = 0,1` m, pentes de 5 % et de 13 % à 18 % | source consultée | `delestre2012limitation` | section 3, éq. (10) | |
| Malpasset : 2600 éléments, Manning 0,033, 17 points de police et 9 sondes du modèle physique au 1/400 ; écarts entre reconstructions (0,04 à 0,14 m) très inférieurs à l'écart aux mesures (RMSD de 3,0 à 4,0 m) | source consultée | `chen2017reconstruction` | IGPM 440 section 5.6, tables 1 à 3 | TELEMAC fournit aussi une table écrite des points P6 à P14 (`telemac2026code`). |

### 2.10. Affirmations de l'analyse initiale corrigées par les relevés

L'analyse de conception initiale, qui n'est pas versée au dépôt, portait des affirmations de mémoire ; le relevé du schéma 2D les a confrontées aux sources. Chaque point garde le statut de ce qui le corrige.

1. « CFL inférieure ou égale à 0,5, condition de positivité avec reconstruction hydrostatique » : inexact tel quel. Audusse et al. énoncent une condition par interface sans facteur 1/2 (proposition 2.2, source consultée) ; le 1/2 dépend du flux ; en 2D, les preuves consultées sont en somme sur les directions (source consultée) ; FullSWOF emploie C = 1 en 1D et C = 0,5 en 2D à l'ordre 1 (source consultée). Pour le HLL du projet, la limite 0,5 sur les vitesses de face est une dérivation recoupée (D1).
2. « HLLC est le choix le plus courant des codes récents » : non établi. Parmi les codes lus, seuls HiPIMS et DiffSWE2d l'emploient (source consultée).
3. HLLC « à vitesses d'Einfeldt » : la formulation de Toro reprise par Xia et al. emploie l'approximation à deux détentes et les vitesses de lit sec `u ± 2c` (source consultée).
4. Tableau des codes, LISFLOOD-FP 8.0 : confirmé (GPL v3, DG2 4 à 12 fois plus coûteux par élément mais valant une grille 2 à 4 fois plus fine, GPU 2,5 à 4 fois 16 cœurs au-delà du million ; source consultée, sauf le facteur 4 à 12 qui est un relevé indirect). À ajouter : 8.0 calcule en double, 8.1 à 8.3 en simple sur GPU ; 8.1 porte ACC sur GPU, pas un FV2 ; la table 1 de SERGHEI attribue à tort une licence BSD à LISFLOOD-FP 8.0 (source consultée).
5. FullSWOF « flux HLL et MUSCL ; CeCILL » : confirmé (HLL par défaut parmi plusieurs flux ; MUSCL et ENO ; CeCILL-V2 ; source consultée). À ajouter : le frottement semi-implicite existe en Manning et en Darcy-Weisbach.
6. Limite de Delestre et al. « lames minces sur forte pente où la marche de fond dépasse la hauteur d'eau » : confirmé, c'est le critère (9) (source consultée). Mais la fraction de gravité perdue existe aussi en régime entièrement mouillé (`1 - r/2`, Chen et Noelle éq. 5.7 ; source consultée et dérivation recoupée) : Chen et Noelle ne corrigent que le régime partiellement mouillé. Parmi les reconstructions examinées, seule la SRM de Xia et al. capte toute la gravité aux faces intérieures pour une hauteur uniforme active sur un plan (déduction de l'agent recoupée par le calcul du contradicteur : dérivation recoupée ; pas une phrase des auteurs).
7. Chen et Noelle (2017) : référence confirmée (SIAM J. Numer. Anal. 55(2), 758-784), mais le titre publié est « A New Hydrostatic Reconstruction Scheme Based on Subcell Reconstructions » ; la version IGPM 440 de 2015 porte un autre titre (source consultée).
8. Dressler « SWASHES section 4.1.3, solution approchée » : confirmé. Malpasset, Manning 0,033 et modèle au 1/400 avec sondes : confirmé par Chen et Noelle, section 5.6 (source consultée).
9. « Sec et mouillé : la CFL de positivité suffit en ordre 1 » : à nuancer pour le cap GPU, car les codes rapides (LISFLOOD-FP 8.3, WarpFlow) calculent en simple précision ; Brodtkorb et al. montrent que la simple précision viole la conservation de la masse au niveau de l'arrondi, et la formulation en écart à une référence est la parade publiée (source consultée).
10. Cap CAP-1 : la prépublication de LISFLOOD-FP 8.3 existe (egusphere-2026-6299) ; chiffres exacts : 10 643 280 mailles dont 4 677 444 actives, 24 h en 9,4 min sur A100, simple précision, FV1 HLL. WarpFlow annonce 166 millions de mailles (91 millions de terrain) pour 2 h en 14,4 min sur RTX 4080, avec un schéma non capteur de chocs critiqué par les rapporteurs (source consultée).

---

## Partie 3. Sources fermées ou non lues

| Source | Ce qui a été tenté | Ce qui en dépend |
|---|---|---|
| Audusse et al. (2004), copie de FU Berlin sur core.ac.uk (https://core.ac.uk/download/267950648.pdf) | défi Cloudflare, refusé | Rien : la version publiée a été lue par le contradicteur sur la copie UCSC et la copie indexée de FU Berlin. |
| Audusse et Bristeau (2005), HAL inria-00070738 (`audusse2005bristeau`) | protection anti-robots | Aucune affirmation de la partie 2 ; la référence reste une hypothèse. |
| Livre de Bouchut (2004) (`bouchut2004book`) | non accessible | Aucune affirmation de la partie 2. |
| Livre de Toro (2001) (`toro2001shock`) | seule la notice de l'éditeur a été lue | La formulation HLLC repose sur Xia et al., leur thèse et Liang et al., pas sur le livre. |
| Articles originaux du HLLC (`toro1994hllc`, `toro2019hllc`) | non ouverts | L'origine du HLLC reste un relevé indirect. |
| Rapport INRIA RR-4282 de Bristeau et Coussin (`bristeau2001rr4282`) | HAL refusé | La formule du frottement semi-implicite est lue chez FullSWOF seulement. |
| Thèse de Delestre (2010), https://theses.hal.science/tel-00587197/document | protection anti-robots | Aucune affirmation de la partie 2. |
| Version publiée de Chen et Noelle, copie de Tsinghua | ouverte par fragments indexés (LECTURES), sans réponse en accès direct (RELECTURE) ; le PDF de RWTH a servi | Les numéros de la version publiée reposent sur ces deux accès partiels ; les équations de fraction (5.5) à (5.8) ne sont relevées que dans le rapport IGPM 440. |
| Xia et al. (2017), PDF de l'éditeur (https://onlinelibrary.wiley.com/doi/pdfdirect/10.1002/2016WR020055 et https://agupubs.onlinelibrary.wiley.com/doi/pdf/10.1002/2016WR020055), notice Newcastle https://eprints.ncl.ac.uk/237772, dépôt Loughborough https://dspace.lboro.ac.uk/dspace-jspui/handle/2134/34197 | page HTML au lieu du PDF, absence de réponse, erreur 403 | Contourné par le dépôt figshare de Loughborough et par le HTML de l'éditeur avec la thèse ; le signe de l'éq. (29) est lu dans l'article de 2018. |
| Bouchut et Morales de Luna (2010), accès direct à la copie d'auteur | échec de l'accès direct, pages indexées lues | Les calculs de fraction du contradicteur sur ce schéma. |
| Démonstration de la positivité de Berthon et Foucher dans le PDF `hydrostatic_upwind.pdf` | omise par les auteurs dans cette version | La positivité de ce schéma repose sur l'énoncé du théorème 1 et sur l'autre PDF (`upwind_hydro.pdf`) ; la correspondance des deux PDF avec l'article publié n'est pas établie. |
| TRITON, manuscrit chez l'éditeur (https://www.sciencedirect.com/science/article/am/pii/S1364815221000773) | page HTML au lieu du manuscrit | Contourné par OSTI ; la précision flottante et les valeurs BLUPS ne sont pas relevées. |
| Réponse des auteurs de WarpFlow aux rapporteurs (pièce jointe AC1) | non lue | La portée des premiers bancs comparatifs avec LISFLOOD-FP 8.3 annoncés par les auteurs. |
| Sources officielles de FullSWOF_2D et site de SWASHES (idpoisson.fr en HTTP 503, sourcesup.renater.fr sans réponse, Software Heritage refusé) | 29 décembre 2026 | FullSWOF écarté comme oracle ; fichier LICENSE de FullSWOF non lu ; SWASHES disponible seulement par un paquet tiers. |
| Fichier LICENSE de LISFLOOD-FP 8.3 | non lu | La contradiction de licence de la partie 2.8. |
| Dépôt `serghei-model/serghei-tests` (404 sans authentification) et contenu de l'archive Zenodo 7041392 (aperçu sans réponse) | 29 décembre 2026 | Les entrées exactes du cas de Ritter de SERGHEI ; la compatibilité des cas de la v1.0 avec la v2.1.0. |
| Livre et articles cités par Xia et al. sur le frottement (Song et al. 2011, Liang et Marche 2009, Burguete et al. 2008) | non ouverts | Leur analyse repose sur la lecture qu'en font Xia et al. |
| Dépôts bloqués pour les couplages : mediaTUM, theses.hal.science, portal.fis.tum.de, PubMed Central (pages anti-robots), ascelibrary.com, esaim-m2an.org, core.ac.uk (erreur 403), sedhyd.org (404) | 29 décembre 2026 | Thèses de Mintgen, Zeng et Espinosa Pelaez, article de Choudhary et al., couplage TELEMAC 2D-3D, cas du barrage de Garrison : voir `docs/science/couplages-etat-de-l-art.md`. |
| Affirmations S12 et S19 de la note sur les modèles locaux | tirées de l'analyse de conception, non versée au dépôt | Coûts estimés, limites de SPH, condition de validité d'une interface à sens unique : hypothèses. |

Vérification : compilée par un agent (Claude Opus) le 29 décembre 2026 à partir de relevés faits à la source par des agents et des lectures du contradicteur (autre fournisseur) ; non relue par un humain. Mise à jour par Codex pour les hypothèses relatives aux bords. Pour cette reprise, second fournisseur : non disponible (V4). Nouvelle vérification indépendante en attente.
