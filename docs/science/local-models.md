# Modèles locaux : instruction de la trajectoire en deux branches

| Élément | Valeur |
|---|---|
| Lot | R0, R-A2, étape 4 |
| Lignes concernées | F-LOC-001 à F-LOC-004 (`à l'étude`) ; F-LOC-005, F-1D-004 et F-1D-005 (`écarté`) |
| Phases servies | D4a (branche A, modèle non hydrostatique qui prolonge le 2D), D4b (branche B, CFD 3D en essai de recherche borné) |
| Statut | Note d'instruction. Elle ne choisit aucune famille, aucun code et aucun cas : ces choix reviennent aux essais d'entrée de D4a et de D4b |

Cette note ne promet rien de plus que `docs/PRODUCT.md` (sections 1.5, 4.4 et 5). Chaque fait important renvoie à la table des sources de la section 7, avec son statut. Les équations sont données en notation texte : `d/dt` et `d/dx` désignent des dérivées partielles, `div` la divergence, `grad` le gradient.

## 1. À quoi servent ces modèles, et ce qu'ils ne sont pas

Le modèle 2D du produit résout les équations de Saint-Venant : il suppose que la pression croît comme dans une eau au repos (pression hydrostatique) et que la vitesse est la même sur toute la hauteur d'eau. Ces deux hypothèses sont justes tant que l'écoulement est mince et que ses lignes de courant restent presque parallèles au fond. Elles tombent dès que l'eau accélère verticalement de façon notable.

Situations où le 2D hydrostatique se trompe, ou ne sait pas calculer :

- **Déversoir et seuil** : au-dessus de la crête, les lignes de courant se courbent ; la pression au fond s'écarte de l'hydrostatique et la relation entre hauteur et débit change. Le 2D ne la retrouve qu'avec une loi d'ouvrage empirique (F-2D-005), pas par le calcul.
- **Ressaut ondulé** : près du régime critique, le ressaut prend la forme d'un train d'ondes stationnaires. Sous ces ondes, la pression n'est pas hydrostatique : son gradient est plus fort sous les creux et plus faible sous les crêtes [S3]. Le 2D hydrostatique ne produit pas ces ondulations, ou les produit pour de mauvaises raisons numériques.
- **Courbure forte des lignes de courant** : écoulement sur un obstacle marqué, changement brusque de pente, entrée dans un ouvrage.
- **Jet, nappe décollée, écoulement sous vanne** : la surface libre se décolle, se replie ou devient multivaluée (plusieurs surfaces au-dessus d'un même point du plan). Aucun modèle qui décrit la surface par une seule cote par point ne peut les représenter ; c'est le domaine de la branche B [S1, S2].

**Critère physique simple pour reconnaître ces situations** (ordre de grandeur dérivé ici, hypothèse à faire relire). Dans un écoulement de vitesse U dont les lignes de courant ont un rayon de courbure R, l'écart de pression à l'hydrostatique sur une hauteur h est de l'ordre de rho U^2 h / R, à comparer à la pression hydrostatique rho g h. Le rapport vaut U^2 / (g R) = Fr^2 h / R, où Fr = U / sqrt(g h) est le nombre de Froude. Le 2D hydrostatique est acceptable quand ce rapport est petit devant 1. Il ne l'est plus quand la courbure est comparable à la hauteur d'eau (R de l'ordre de h) dans un écoulement proche du critique (Fr voisin de 1). Pour les ondes, le critère équivalent est le rapport entre hauteur d'eau et longueur d'onde : plus il est grand, plus la dispersion compte. Les ressauts ondulés s'observent pour des nombres de Froude amont compris entre 1 et 3 environ [S3]. Aucun seuil chiffré de ce critère n'est publié dans les sources lues : le fixer serait un résultat d'essai, pas une donnée.

**Ce que ces modèles ne sont pas.** Ils ne remplacent pas le 2D sur une vallée : ils servent une zone de quelques dizaines de mètres autour d'un ouvrage ou d'un accident du lit. Ils ne s'activent jamais seuls : le choix automatique du niveau de modèle est écarté (F-1D-005). Ils ne renvoient rien au 2D : le couplage à double sens est écarté (F-1D-004). La branche B n'est pas une CFD 3D généraliste, qui est écartée (F-LOC-005) : c'est un essai sur un seul cas d'ouvrage, avec un statut de recherche.

## 2. Branche A : un modèle non hydrostatique qui prolonge le 2D (D4a)

Trois familles sont candidates. Toutes gardent une surface libre univaluée et le même maillage horizontal que le 2D ; elles diffèrent par la façon de représenter la verticale.

### 2.1. Serre-Green-Naghdi (moyenné sur la verticale)

**Équations** (une dimension horizontale, fond plat, forme dite classique, recopiées de [S5]) :

    d/dt(h) + d/dx(h u) = 0
    d/dt(h u) + d/dx(h u^2 + g h^2 / 2 + p_nh) = 0
    p_nh = -(1/3) * ( h^3 * d/dx(u') - 2 h^3 * (d/dx u)^2 ),  avec u' = d/dt(u) + u d/dx(u)

Ici h est la hauteur, u la vitesse moyennée sur la verticale, p_nh la contribution non hydrostatique intégrée sur la hauteur. Avancer en temps demande d'inverser l'opérateur elliptique T(v) = h v - (1/3) d/dx(h^3 d/dx(v)), défini positif tant que h > 0 [S5]. La forme à fond variable et la forme en deux dimensions horizontales ne sont pas recopiées ici : à prendre dans les articles et à faire relire par le contradicteur. Une forme dite de relaxation hyperbolique remplace l'inversion elliptique par deux équations de transport supplémentaires et un paramètre de relaxation lambda ; elle permet un pas de temps entièrement explicite [S5].

**Hypothèses** : écoulement mince et faiblement dispersif, fortement non linéaire ; vitesse horizontale uniforme sur la verticale ; pression non hydrostatique quadratique en profondeur (hypothèse de la famille, à vérifier dans [S4]). **Traite** : ondes dispersives, ressaut ondulé, courbure modérée. **Ne traite pas** : profil vertical de vitesse, déferlement sans ajout d'un critère extérieur, surface multivaluée. Les auteurs de la famille VAM la jugent en difficulté sur le déferlement des ruptures de barrage à faible hauteur aval [S7]. **Coût relatif au 2D** : non chiffré dans les sources lues ; la forme elliptique peut augmenter nettement le coût par rapport à Saint-Venant [S6, relevé indirect].

### 2.2. Modèles moyennés à moments verticaux (VAM)

**Équations** (plan vertical, fond plat, d'après [S7]). Les profils supposés, avec chi = (z - z_b) / h :

    u = u0 + u1 * (2 chi - 1)                       vitesse horizontale linéaire
    w = w_b + w2 * 4 chi (1 - chi) + w_s * chi      vitesse verticale parabolique
    p = rho g h (1 - chi) + p1 (1 - chi) + p2 * 4 chi (1 - chi)

La forme du terme en p1 n'a pas été lue exactement : [S7] décrit p1 comme l'excès de pression au fond et p2 comme l'écart à mi-hauteur à une loi linéaire, ce qui est cohérent avec l'écriture ci-dessus, à vérifier. Le système comporte la masse d/dt(h) + d/dx(q) = 0, la quantité de mouvement horizontale (où apparaissent u1^2 h / 3, h p1 / (2 rho) et 2 h p2 / (3 rho)), la quantité de mouvement verticale moyennée, et trois équations de moments (moment de la continuité, de la quantité de mouvement horizontale, de la quantité de mouvement verticale), soit six inconnues (h, u0, u1, w2, p1, p2) [S7]. La forme exacte de chaque terme reste à recopier des articles.

**Hypothèses** : profils polynomiaux imposés sur la verticale ; contraintes normales négligées, contrainte de cisaillement linéaire sur la hauteur dans [S7]. **Traite** : écoulements non hydrostatiques et ondes déferlées dans le cas des ruptures de barrage, avec un accord jugé acceptable avec l'expérience [S7] ; un profil vertical de vitesse sommaire (linéaire). **Ne traite pas** : surface multivaluée, profil de vitesse plus riche qu'une droite. La version sans u1 ni w2 a la même relation de dispersion linéaire que Serre-Green-Naghdi [S7]. **Coût relatif au 2D** : plus cher que Saint-Venant (cinq équations hyperboliques au lieu de deux, six équations algébriques par maille dans l'étape implicite), sans rapport chiffré [S7] ; coût comparable à Serre-Green-Naghdi et précision comparable à un modèle à deux couches selon [S8, relevé indirect]. Le nom « VAMONOS » désigne un projet et un jeu de mesures sur déversoirs, pas un modèle (section 2.6).

### 2.3. Multicouche non hydrostatique (SWASH, Basilisk, NHWAVE)

**Équations** (forme du module non hydrostatique de Basilisk, recopiée de [S9], pour chaque couche k d'épaisseur h_k) :

    d/dt(h_k) + div(h u)_k = 0
    d/dt(h u)_k + div(h u u)_k = -g h_k grad(eta) - grad(h phi)_k + [phi grad(z)]_k
    d/dt(h w)_k + div(h w u)_k = -[phi]_k
    div(h u)_k + [w - u . grad(z)]_k = 0

eta est la cote de la surface libre, phi la pression non hydrostatique, w la vitesse verticale. La notation [.]_k désigne, d'après sa forme, l'écart d'une grandeur entre les interfaces haute et basse de la couche : à confirmer dans [S10]. Le modèle hydrostatique est le même système sans phi ni w [S9]. SWASH résout les équations de Saint-Venant non linéaires avec pression non hydrostatique sur des couches qui suivent le terrain ; la pression est séparée en partie hydrostatique et non hydrostatique, le pas de temps suit une méthode de projection, et l'équation de pression est résolue par BiCGSTAB, avec un préconditionnement ILU conseillé quand le nombre de couches est grand (environ 30) [S11]. NHWAVE résout Navier-Stokes incompressible en coordonnées sigma [S2, relevé indirect].

**Hypothèses** : surface libre univaluée ; nombre fixe de couches (SWASH) ou couches lagrangiennes sur la verticale (Basilisk) ; fermeture de turbulence k-epsilon verticale disponible dans SWASH [S11]. **Traite** : profils verticaux de vitesse, ondes dispersives (SWASH annonce une bonne dispersion linéaire jusqu'à kd voisin de 8 avec deux couches et 16 avec trois [S11]), écoulements autour de petits ouvrages hydrauliques et ondes de crue en rivière [S11]. **Ne traite pas** : jets, nappes décollées, surfaces repliées. **Coût relatif au 2D** : non chiffré dans les sources lues ; il croît avec le nombre de couches et avec le coût du solveur de pression [S12, hypothèse]. Un indicateur publié qui n'applique la correction non hydrostatique que là où elle compte annonce environ 40 % de coût en moins sur des cas de type tsunami [S13] : c'est une piste de réduction, pas un chiffre du rapport au 2D.

### 2.4. Ce que change le solveur de pression

Le 2D du produit est explicite sur grille uniforme : chaque maille se met à jour à partir de ses voisines, ce qui se parallélise et se porte sur carte graphique sans difficulté. Les trois familles ci-dessus, dans leur forme classique, ajoutent à chaque pas de temps un système linéaire global (elliptique) pour la pression ou pour la vitesse. C'est une autre classe numérique : il faut une bibliothèque d'algèbre creuse, un critère d'arrêt, et une preuve que le résultat ne dépend pas du nombre de fils (plan D4a, risques). Sur carte graphique, un solveur itératif global se porte moins bien qu'un schéma local [hypothèse], et aucune source lue ne mesure ce surcoût pour ces familles. Deux échappatoires existent dans la littérature, sans chiffre de coût lu : la relaxation hyperbolique de Serre-Green-Naghdi, entièrement explicite [S5], et les relaxations par colonnes accélérées par multigrille de Basilisk [S10, relevé indirect]. Une implémentation sur carte graphique d'un modèle non hydrostatique moyenné a été publiée en 2018 [S8, relevé indirect].

### 2.5. Synthèse de la branche A

| Famille | Verticale | Système global par pas | Coût relatif au 2D | Code ouvert de référence | Compatible grille uniforme |
|---|---|---|---|---|---|
| Serre-Green-Naghdi | Vitesse uniforme | Oui (forme classique) ; non (relaxation hyperbolique) | Non chiffré | Aucun identifié dans cette note | Oui [hypothèse] |
| VAM | Vitesse linéaire, pression à deux paramètres | Oui (étape implicite) | Non chiffré ; comparable à Serre-Green-Naghdi [S8] | Aucun identifié dans cette note | Oui [hypothèse] |
| Multicouche | N couches | Oui (projection) | Non chiffré, croît avec N | SWASH (GNU GPL [S11]), Basilisk (GPL v3, fichier de licence lu), NHWAVE (licence non vérifiée) | Oui [hypothèse] ; maillages propres à chaque code non relevés |

### 2.6. Mesures de laboratoire publiées en fichiers

| Jeu | Contenu | Licence et taille | Statut |
|---|---|---|---|
| Ressauts sur fond irrégulier, Zenodo 10581318 | Canal de 15 m sur 0,405 m, obstacle gaussien, 8 essais permanents et 8 transitoires ; surface libre dans tous les essais, pression au fond par piézomètres dans les essais permanents ; déjà utilisé pour un modèle de type Boussinesq et un modèle VAM variationnel [S14] | CC BY 4.0, un fichier de 2,5 Go [S14] | Source consultée |
| VAMONOS, déversoirs, Zenodo 5062775 | Canal de 15 m, section 0,5 m sur 0,5 m, neuf déversoirs, chacun noyé et dénoyé, débit voisin de 30 l/s ; hauteurs d'eau sur environ 125 points ; pas de vitesses [S15] | CC BY 4.0, 1,3 Go dont 1,4 Mo de données traitées [S15] | Source consultée |
| Obstacles en série, Zenodo 16210418 | Écoulements turbulents sur séries d'obstacles (gaussien, log-normal, dune) [S16] | CC BY 4.0, 2,52 Go [S16] | Relevé indirect |

La pression au fond mesurée sur l'obstacle gaussien est l'observable la plus directement liée à l'hypothèse que la branche A lève : c'est elle qui sépare un modèle hydrostatique d'un modèle non hydrostatique, au-delà de la seule surface libre.

## 3. Branche B : CFD 3D à surface libre, essai de recherche borné (D4b)

### 3.1. Volume de fluide eulérien avec projection (VOF)

**Équations** (forme générale, incompressible, deux phases eau et air ; écriture standard non recopiée d'une source, à faire relire) :

    div(u) = 0
    d/dt(rho u) + div(rho u u) = -grad(p) + div(mu_eff (grad u + grad u^T)) + rho g
    d/dt(alpha) + div(alpha u) = 0
    rho = alpha rho_eau + (1 - alpha) rho_air,  mu de même

alpha est la fraction volumique d'eau dans la maille ; mu_eff ajoute la viscosité turbulente d'un modèle moyenné (RANS). La tension superficielle est négligée à l'échelle d'un ouvrage [hypothèse]. La pression se calcule par une équation de Poisson à chaque pas (méthode de projection) ; dans OpenFOAM, le solveur interFoam traite deux phases incompressibles immiscibles avec l'algorithme PIMPLE et une pression diminuée de sa part hydrostatique, p_rgh [S17] ; son traitement de l'interface (limiteur MULES, terme de compression) est un relevé indirect.

**Hypothèses** : fluide incompressible, modèle de turbulence moyenné, maillage 3D qui résout la zone d'intérêt. **Traite** : géométrie quelconque, jets, nappes décollées, écoulements sous vanne, surface multivaluée. **Ne traite pas** sans modèle supplémentaire : entraînement d'air fin, cavitation (hors produit, section 5.2 de `PRODUCT.md`). **Coût relatif au 2D** : non chiffré ; ordre de grandeur estimé de 10^6 à 10^8 mailles pour un cas d'ouvrage [S12, hypothèse], avec un solveur de Poisson 3D et un modèle de turbulence à chaque pas. **Compatibilité** : rien à partager avec le schéma 2D explicite, sauf la bibliothèque d'algèbre creuse que D4a aura choisie (plan D4b, lot D4b-2). **Code de référence** : OpenFOAM, interFoam [S17].

### 3.2. Particules lissées (SPH)

**Équations** (forme générale de la variante faiblement compressible, hypothèse à vérifier dans la documentation du code retenu) : pour chaque particule, Dv/Dt = -grad(p)/rho + g + termes visqueux ; Drho/Dt = -rho div(v) ; une loi d'état relie p et rho, de sorte qu'aucune équation de Poisson n'est résolue. DualSPHysics, code ouvert sous licence LGPL, calcule sur cartes graphiques NVIDIA (une ou plusieurs) et sur processeur, propose des formulations de diffusion de densité, des intégrateurs de Verlet et symplectique, et des conditions d'entrée et de sortie [S18].

**Traite** : surface libre violente, impacts. **Limites connues** : régimes permanents longs, conditions d'entrée et de sortie, bruit de pression [S12, hypothèse ; plan D4b]. **Coût relatif au 2D** : non chiffré. **Compatibilité** : schéma explicite, donc naturellement adapté à la carte graphique ; aucune structure partagée avec la grille uniforme du 2D.

### 3.3. Pourquoi le produit borne cette branche

Le produit écarte la CFD 3D généraliste : chantier d'une tout autre ampleur, qui absorberait le projet (F-LOC-005). Il ne garde qu'un cas d'ouvrage (évacuateur ou écoulement sous vanne) au palier « horizon », sans objectif chiffré tant que le zoom local n'est pas prouvé (`PRODUCT.md`, section 1.5). Trois raisons techniques s'y ajoutent : la branche B ne réutilise ni le schéma ni les tests du 2D ; la taille d'un cas utile approche la limite d'une machine sans dépense (plan D4b, risques) ; un résultat de recherche lu comme un résultat qualifié contredirait la constante 3. D'où la forme de D4b : une question, un cas de laboratoire publié, des critères pré-enregistrés, une boîte de temps, un statut de recherche sur chaque sortie.

## 4. Alimentation par le 2D, dans un seul sens

**Ce qu'il faut reconstruire.** Le 2D fournit à l'entrée du domaine local une hauteur et un débit moyennés sur la verticale. Serre-Green-Naghdi les prend tels quels, mais il lui faut aussi une condition sur sa variable non hydrostatique. VAM demande en plus u1 (cisaillement vertical), w2, p1 et p2. Le multicouche demande une vitesse par couche, donc un profil vertical. Le VOF demande un profil de vitesse et des grandeurs turbulentes (énergie et dissipation, par exemple). La reconstruction d'un profil à partir d'une moyenne n'est pas unique (profil uniforme, loi logarithmique ou loi puissance calée sur le frottement du 2D) ; son effet doit être mesuré, pas supposé [S19, hypothèse ; plan D4a, lot D4a-5].

**Condition de validité de l'interface.** En régime fluvial, une information remonte l'écoulement : le niveau à l'entrée dépend de ce qui se passe à l'aval, donc de l'ouvrage que le modèle local calcule. Imposer à la fois niveau et débit venant du 2D est alors mal posé [S19]. L'alimentation à sens unique n'est exacte que si l'interface est placée en régime torrentiel, ou sur une section de contrôle, ou assez loin de l'ouvrage pour que son influence y soit négligeable, ce qui suppose que le 2D représente déjà l'effet de l'ouvrage sur la ligne d'eau [S19, hypothèse pour le dernier cas]. La même condition est celle que la fiche 1D fixe pour l'emboîtement 1D vers 2D (R-A2, étape 2). Ailleurs, l'erreur doit être mesurée contre un calcul de référence.

**Ce que fait l'état de l'art.** Les couplages 2D vers 3D publiés sont à double sens. FLOW-3D HYDRO définit des blocs « eau peu profonde » et « 3D » dans une même simulation, adjacents ou emboîtés, et le bloc 3D renvoie des informations au bloc 2D [S20]. Mintgen et Manhart (2018) couplent dans les deux sens un Saint-Venant 2D et un RANS 3D, et valident contre les calculs purs [S21] ; leur méthode combine des conditions de Dirichlet et de Neumann selon le régime à l'interface [S21, relevé indirect]. Le modèle shallowInterFoamOL ajoute un recouvrement maille à maille, parce que le couplage d'origine ne laissait pas un ressaut remontant traverser l'interface en régime torrentiel [S22, relevé indirect]. Aucune source n'a été trouvée pour un modèle non hydrostatique en couches alimenté à sens unique par un calcul 2D d'inondation, ni pour un couplage 2D vers VOF à sens unique sur un évacuateur publié en 2023-2026 [S2, liste finale, points 3 et 4]. L'absence de résultat n'est pas une preuve d'absence.

**Le prix du sens unique.** Le remous de l'ouvrage local ne remonte pas dans le 2D : si le 2D ne le représente pas déjà, les deux calculs divergent à l'interface. Une onde réfléchie par l'ouvrage sort du domaine local sans retour. En contrepartie, le sens unique se prouve : bilan de volume à l'interface, contrôle de régime, effet de la reconstruction chiffré. Le double sens est écarté (F-1D-004) tant que le sens unique n'est pas prouvé ; cette note ne plaide pas pour le rouvrir.

## 5. Ce qui déciderait entre les familles

Critères mesurables, chacun associé à l'essai borné qui le mesurerait. Aucun seuil n'est fixé ici : les seuils sont figés avant le premier code du moteur (lot D4a-3, lot D4b-1).

| N° | Critère | Mesure | Essai |
|---|---|---|---|
| K1 | Écart sur la surface libre des déversoirs | Erreur sur les hauteurs aux points de mesure, régimes noyé et dénoyé [S15] | D4a-1 (prototype), puis D4a-7 |
| K2 | Écart sur la pression au fond de l'obstacle gaussien | Erreur aux piézomètres, essais permanents [S14] | D4a-1, puis D4a-7 |
| K3 | Écart sur la position et la forme du ressaut | Surface libre des essais permanents et transitoires [S14] | D4a-7 |
| K4 | Coût par maille et par pas, rapporté au 2D sur la même grille | Temps mesuré sur la machine de référence, avec part du solveur linéaire | D4a-1 et D4a-2 |
| K5 | Déterminisme | Résultats identiques quel que soit le nombre de fils, au résidu fixé | D4a-2 |
| K6 | Robustesse sec et mouillé | Cas de découvrement sans hauteur négative ni divergence | D4a-1 |
| K7 | Sensibilité à la reconstruction d'entrée | Écart entre deux profils reconstruits sur K1 à K3 | D4a-5 |
| K8 | Référence exécutée disponible | Un code tiers ouvert de la famille reproduit un cas de ses auteurs | D4a-3 (branche A), D4b-3 (branche B) |
| K9 | Portage sur carte graphique | Part du temps dans le système global ; nombre d'itérations au résidu fixé | Essai ultérieur, après D5 |
| K10 | Branche B : tenue du cas dans la machine | Mailles ou particules nécessaires pour les observables pré-enregistrés | D4b-1 et D4b-2 |

## 6. Questions ouvertes, et quand elles seront fixées

| N° | Question | Quand |
|---|---|---|
| L1 | Famille de la branche A : Serre-Green-Naghdi, VAM ou multicouche, et forme (elliptique ou relaxée) | Entrée de D4a, essai D4a-1 et décision d'architecture |
| L2 | Bibliothèque d'algèbre creuse en Rust pur pour le système de pression | Entrée de D4a, essai D4a-2 |
| L3 | Code tiers de référence pour la famille retenue ; aucun code ouvert de Serre-Green-Naghdi ou de VAM n'a été identifié dans cette note | Entrée de D4a, lot D4a-3 |
| L4 | Corpus et seuils : jeux de la section 2.6, lecture des notices internes (nombre exact d'essais VAMONOS, fichiers de pression du jeu 10581318) | Entrée de D4a, lot D4a-3, avant le premier code du moteur |
| L5 | Méthode de reconstruction du profil vertical et des grandeurs turbulentes à l'interface | Entrée de D4a, lot D4a-5 |
| L6 | Critère chiffré de détection des zones non hydrostatiques (section 1) : outil d'aide affiché à l'ingénieur, jamais bascule automatique | Non placé ; à rouvrir seulement si un essai le justifie |
| L7 | Famille de la branche B (VOF ou SPH), modèle de turbulence, configuration (jet, nappe ou vanne) | Entrée de D4b, lots D4b-1 et D4b-2 |
| L8 | Cas de laboratoire publié en fichiers ouverts pour la configuration de D4b : aucun n'est identifié dans cette note | Entrée de D4b, lot D4b-1 |
| L9 | Licence de NHWAVE (celle de Basilisk est la GPL v3), exécution en image figée sans lecture du code | Entrée de D4a, lot D4a-3 |

## 7. Sources

Les références complètes sont dans la [bibliographie](bibliography.md). Statuts : « source consultée » (page ouverte pour cette note ou pendant le relevé d'état de l'art du 29 décembre 2026) ; « relevé indirect » (extrait de recherche, notice ou source secondaire) ; « hypothèse » (raisonnement de cette note ou de l'analyse, à vérifier).

| Réf. | Affirmation | Source | Statut |
|---|---|---|---|
| S1 | Jets et nappes hors d'un modèle à surface univaluée | `docs/plans/d4a.md`, section 2 | Source consultée (dépôt) |
| S2 | Familles, codes et absences de résultats | [Relevé de l'état de l'art des couplages](couplages-etat-de-l-art.md), sections 2 et 5 et liste finale | Source consultée (dépôt), statuts internes repris |
| S3 | Ressaut ondulé pour 1 < Fr < 3, pression non hydrostatique sous les ondes | https://staff.civil.uq.edu.au/h.chanson/undular.html | Source consultée |
| S4 | Hypothèses complètes de Serre-Green-Naghdi | Bonneton et al., J. Comput. Phys. 230, 2011, arXiv:1005.1586 | Relevé indirect |
| S5 | Équations classiques et relaxation hyperbolique de Serre-Green-Naghdi | Ranocha et Ricchiuto, arXiv:2408.02665 | Source consultée (forme à fond plat seulement) |
| S6 | Coût de la forme elliptique par rapport à Saint-Venant | Macca, Boscheri, Ricchiuto, arXiv:2510.07539 | Relevé indirect |
| S7 | Profils, équations et coût qualitatif du modèle VAM | Cantero-Chinchilla et al., Water 12(11):3232, 2020, https://www.mdpi.com/2073-4441/12/11/3232 | Source consultée |
| S8 | VAM : coût comparable à Serre-Green-Naghdi, précision d'un modèle à deux couches ; version carte graphique 2018 | Escalante et al., J. Comput. Phys. 504:112882, 2024 ; Escalante, Morales de Luna, Castro, Appl. Math. Comput., 2018 | Relevé indirect |
| S9 | Équations multicouches de Basilisk | https://basilisk.fr/src/layered/README | Source consultée |
| S10 | Projection verticale approchée et relaxations par colonnes accélérées par multigrille | Popinet, J. Comput. Phys. 418:109609, 2020 (résumé, hal-02365730) | Relevé indirect |
| S11 | SWASH : équations, projection, BiCGSTAB, dispersion, applications, GNU GPL | https://swash.sourceforge.io/online_doc/swashuse/swashuse.html | Source consultée |
| S12 | Coûts estimés, limites de SPH, tailles de 10^6 à 10^8 mailles | Analyse de conception du projet (hors dépôt), non sourcée | Hypothèse |
| S13 | Correction non hydrostatique locale, environ 40 % de coût en moins | Firdaus et Behrens, arXiv:2606.27562 | Source consultée (pendant le relevé) |
| S14 | Jeu de ressauts sur obstacle gaussien | https://zenodo.org/records/10581318 ; Scientific Data 11:313, 2024, DOI 10.1038/s41597-024-03135-0 | Source consultée (dépôt) ; relevé indirect (article) |
| S15 | Jeu VAMONOS sur déversoirs | https://zenodo.org/records/5062775 | Source consultée |
| S16 | Jeu d'obstacles en série | Zenodo 16210418 (notice lue, aucun article associé trouvé) | Relevé indirect |
| S17 | interFoam : deux phases, PIMPLE, p_rgh | https://doc.openfoam.com/2312/tools/processing/solvers/rtm/multiphase/interFoam/ | Source consultée |
| S18 | DualSPHysics : LGPL, cartes graphiques, entrées et sorties | https://dual.sphysics.org/ | Source consultée |
| S19 | Condition de validité d'une interface à sens unique ; reconstruction non unique | Raisonnement par les caractéristiques, détaillé dans la [fiche 1D](models/saint-venant-1d.md), section 7 | Hypothèse (raisonnement du projet, à relire par le contradicteur) |
| S20 | FLOW-3D HYDRO, blocs 2D et 3D, double sens | https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/ | Source consultée (pendant le relevé) |
| S21 | Mintgen et Manhart 2018, double sens, J. Hydraul. Res. 56(6) | http://www.iahr.org/library/infor?pid=4079 | Source consultée (résumé) ; relevé indirect (méthode) |
| S22 | shallowInterFoamOL, recouvrement | Thèse TUM, mediaTUM 1546649 | Relevé indirect |

Vérification : rédigée par un agent (Claude Opus) le 29 décembre 2026 d'après le relevé d'état de l'art ; équations non encore relues par le contradicteur.
