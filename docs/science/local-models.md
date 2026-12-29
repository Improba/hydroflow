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
- **Ressaut ondulé** : près du régime critique, le ressaut peut prendre la forme d'un train d'ondes stationnaires. Sous ces ondes, la pression n'est pas hydrostatique : son gradient est plus fort sous les creux et plus faible sous les crêtes [S3]. Le 2D hydrostatique ne produit pas ces ondulations, ou les produit pour de mauvaises raisons numériques.
- **Courbure forte des lignes de courant** : écoulement sur un obstacle marqué, changement brusque de pente, entrée dans un ouvrage.
- **Jet, nappe décollée, écoulement sous vanne** : la surface libre se décolle, se replie ou devient multivaluée (plusieurs surfaces au-dessus d'un même point du plan). Aucun modèle qui décrit la surface par une seule cote par point ne peut les représenter ; c'est le domaine de la branche B [S1, S2].

**Deux ordres de grandeur pour reconnaître ces situations** (indicateurs, pas critères suffisants). Le premier vient de la quantité de mouvement verticale d'Euler : d/dz(p - p_hydro) = -rho Dw/Dt, où Dw/Dt est l'accélération verticale d'une particule. Sur une trajectoire presque horizontale, en écoulement quasi stationnaire, quand l'accélération normale a une composante verticale significative, Dw/Dt est d'ordre U^2 / R, où R est le rayon de courbure de la trajectoire (en régime quasi stationnaire, celui de la ligne de courant) dans le plan vertical. Sur une hauteur h, l'écart à l'hydrostatique rapporté à rho g h est alors d'ordre U^2 / (g R) = Fr^2 h / R, avec Fr = U / sqrt(g h) [S26]. Un rapport petit devant 1 rend l'hypothèse hydrostatique plausible ; un rapport d'ordre 1 (courbure comparable à la hauteur, écoulement proche du critique) la condamne. Ce n'est qu'un ordre de grandeur : il ne couvre ni l'accélération locale d'un écoulement instationnaire, ni les cas où la courbure est surtout horizontale. Le second, distinct, porte sur les ondes : la dispersion est négligeable quand k h = 2 pi h / lambda est petit devant 1 (lambda longueur d'onde). La relation exacte des ondes linéaires, omega^2 = g k tanh(k h), s'écarte de la relation non dispersive omega^2 = g h k^2 par une première correction relative d'ordre (k h)^2 / 3 [S26]. Aucun seuil chiffré de ces indicateurs n'est publié dans les sources lues : le fixer serait un résultat d'essai, pas une donnée.

Pour le ressaut ondulé, la source illustre des cas à Fr = 1,2 et 1,6 et désigne comme « proches du critique » les écoulements pour lesquels 0,3 < Fr < 3 [S3]. Ce ne sont pas des bornes universelles : l'apparition et la disparition des ondulations dépendent de la géométrie (rapport de la largeur à la hauteur critique), du frottement de paroi et de l'état de l'écoulement amont ; une étude rapporte une disparition entre Fr = 1,5 et 2,9 selon les essais [S27, relevé indirect].

**Ce que ces modèles ne sont pas.** Ils ne remplacent pas le 2D sur une vallée : ils servent une zone locale autour d'un ouvrage ou d'un accident du lit, dont l'étendue se règle sur la longueur d'influence de l'ouvrage, pas sur une longueur fixée d'avance. Ils ne s'activent jamais seuls : le choix automatique du niveau de modèle est écarté (F-1D-005). Ils ne renvoient rien au 2D : le couplage à double sens est écarté (F-1D-004). La branche B n'est pas une CFD 3D généraliste, qui est écartée (F-LOC-005) : c'est un essai sur un seul cas d'ouvrage, avec un statut de recherche.

## 2. Branche A : un modèle non hydrostatique qui prolonge le 2D (D4a)

Trois familles sont candidates. Toutes gardent une surface libre univaluée et le même maillage horizontal que le 2D ; elles diffèrent par la façon de représenter la verticale.

### 2.1. Serre-Green-Naghdi (moyenné sur la verticale)

**Équations** (une dimension horizontale, fond plat, forme dite classique, recopiées de [S5]) :

    d/dt(h) + d/dx(h u) = 0
    d/dt(h u) + d/dx(h u^2 + g h^2 / 2 + p_nh) = 0
    p_nh = -(1/3) * ( h^3 * d/dx(u') - 2 h^3 * (d/dx u)^2 ),  avec u' = d/dt(u) + u d/dx(u)

Ici h est la hauteur, u la vitesse moyennée sur la verticale, p_nh la pression non hydrostatique intégrée sur la hauteur et divisée par rho (elle a les unités d'un flux de quantité de mouvement par unité de largeur). Le contradicteur a retrouvé cette expression, signe compris, en intégrant -rho Dw/Dt avec w = -z' d/dx(u) (z' compté depuis le fond) et une pression non hydrostatique nulle en surface [S26]. Avancer en temps demande d'inverser l'opérateur elliptique T(v) = h v - (1/3) d/dx(h^3 d/dx(v)) [S5]. Sous des conditions aux limites qui annulent le terme de bord (périodicité par exemple), la forme quadratique associée vaut l'intégrale de h v^2 + h^3 (d/dx v)^2 / 3 ; une borne uniforme h >= h_min > 0 donne la coercivité usuelle, ce qui pose la question des zones sèches [S26]. La forme à fond variable et la forme en deux dimensions horizontales ne sont pas recopiées ici : à prendre dans les articles et à faire relire par le contradicteur.

**Propriété vérifiée par calcul formel.** Linéarisé autour de h = H, u = 0, le système donne d/dt(h') + H d/dx(u') = 0 et d/dt(u') + g d/dx(h') - (H^2/3) d/dt(d2/dx2(u')) = 0, d'où la relation de dispersion omega^2 = g H k^2 / (1 + (k H)^2 / 3) ; le témoin sans pression non hydrostatique redonne omega^2 = g H k^2 [S26]. Son développement concorde au premier ordre en (k H)^2 avec la relation exacte omega^2 = g k tanh(k H).

**Forme relaxée.** Une forme dite de relaxation hyperbolique remplace l'inversion elliptique par deux équations d'évolution supplémentaires (pour h w et h eta, où w et eta sont des variables auxiliaires) qui portent des termes sources de relaxation, avec un paramètre lambda ; le flux de quantité de mouvement y contient (lambda / 3) eta (1 - eta / h), et le système redonne la forme classique quand lambda tend vers l'infini [S5]. Elle permet un pas de temps entièrement explicite, mais la célérité augmente avec lambda (c^2 = g h + lambda eta^2 / h^2), ce qui réduit le pas de temps [S5].

**Hypothèses** : écoulement mince et faiblement dispersif, fortement non linéaire ; vitesse horizontale uniforme sur la verticale ; pression non hydrostatique quadratique en profondeur (hypothèse de la famille, à vérifier dans [S4]). **Traite** : ondes dispersives, ressaut ondulé, courbure modérée. **Ne traite pas** : profil vertical de vitesse, déferlement sans ajout d'un critère extérieur, surface multivaluée. Les auteurs de la famille VAM la jugent en difficulté sur le déferlement des ruptures de barrage à faible hauteur aval [S7]. **Coût relatif au 2D** : non chiffré dans les sources lues ; la forme elliptique peut augmenter nettement le coût par rapport à Saint-Venant [S6, relevé indirect].

### 2.2. Modèles moyennés à moments verticaux (VAM)

**Équations** (plan vertical, fond plat, d'après [S7]). Les profils supposés, avec chi = (z - z_b) / h :

    u = u0 + u1 * (2 chi - 1)                       vitesse horizontale linéaire
    w = w_b (1 - chi) + w2 * 4 chi (1 - chi) + w_s * chi      vitesse verticale parabolique
    p = (rho g h + p1 + 4 chi p2) * (1 - chi)

w_b et w_s sont les vitesses verticales au fond et en surface, p1 l'excès de pression au fond par rapport à l'hydrostatique, p2 l'écart à mi-hauteur à une loi linéaire [S7]. La vitesse verticale moyenne qui en découle, w_b / 2 + 2 w2 / 3 + w_s / 2, est celle que l'article écrit après son équation (6), et la pression moyenne fait apparaître p1 / 2 + 2 p2 / 3 [S7, S26]. Une première version de cette note écrivait w = w_b + ... + w_s chi, qui donne w(1) = w_b + w_s au lieu de w_s : l'erreur a été relevée par le contradicteur [S26]. Le système comporte la masse d/dt(h) + d/dx(q) = 0, la quantité de mouvement horizontale (où apparaissent u1^2 h / 3, h p1 / (2 rho) et 2 h p2 / (3 rho)), la quantité de mouvement verticale moyennée, et trois équations de moments (moment de la continuité, de la quantité de mouvement horizontale, de la quantité de mouvement verticale), soit six équations pour six inconnues (h, u0, u1, w2, p1, p2) [S7]. Le moment de u^2 ajoute u1^2 / 3 à u0^2 [S26]. La forme exacte de chaque terme reste à recopier des équations (4) à (9) de l'article.

**Hypothèses** : profils polynomiaux imposés sur la verticale ; contraintes normales négligées, contrainte de cisaillement linéaire sur la hauteur dans [S7]. **Traite** : écoulements non hydrostatiques et ondes déferlées dans le cas des ruptures de barrage, avec un accord jugé acceptable avec l'expérience [S7] ; un profil vertical de vitesse sommaire (linéaire). **Ne traite pas** : surface multivaluée, profil de vitesse plus riche qu'une droite. La version sans u1 ni w2 correspond à Serre-Green-Naghdi (équation 21 de l'article) [S7, S26]. **Coût relatif au 2D** : plus cher que Saint-Venant (cinq équations hyperboliques au lieu de deux, et un système implicite global de six équations algébriques par maille), sans rapport chiffré [S7]. **Coût relatif à Serre-Green-Naghdi** : non chiffré ; le résumé d'une étude de 2024 annonce un effort de calcul semblable, sans mesure de temps à résolution et critère d'erreur comparables dans le résumé, et une précision physique comparable à celle d'un modèle à deux couches dans ses comparaisons [S8]. Le nom « VAMONOS » désigne un projet et un jeu de mesures sur déversoirs, pas un modèle (section 2.6).

### 2.3. Multicouche non hydrostatique (SWASH, Basilisk, NHWAVE)

**Équations** (forme du module non hydrostatique de Basilisk, recopiée de [S9], pour chaque couche k d'épaisseur h_k) :

    d/dt(h_k) + div(h u)_k = 0
    d/dt(h u)_k + div(h u u)_k = -g h_k grad(eta) - grad(h phi)_k + [phi grad(z)]_k
    d/dt(h w)_k + div(h w u)_k = -[phi]_k
    div(h u)_k + [w - u . grad(z)]_k = 0

eta est la cote de la surface libre, w la vitesse verticale, phi la pression non hydrostatique par unité de masse (phi = p_nh / rho si p_nh est en pascals), et (h phi)_k = h_k fois la moyenne de phi sur la couche. Pour une grandeur f, [f]_k = f(k+1/2) - f(k-1/2) est la différence entre sa valeur à l'interface haute et à l'interface basse de la couche k ; l'intégration de grad(phi) entre interfaces mobiles donne bien -grad(h phi)_k + [phi grad(z)]_k [S10, S26]. **Retour à l'hydrostatique** : on annule phi et on retire l'équation d'évolution de w [S9, S26]. La contrainte d'incompressibilité ne se supprime pas en y effaçant w : cela imposerait une condition artificielle sur les vitesses horizontales ; elle sert alors à diagnostiquer w, ou disparaît du système horizontal si w n'est plus demandé [S26]. **Conditions verticales** : un solveur doit préciser l'imperméabilité du fond (vitesse normale nulle à l'interface basse de la première couche, fond fixe), la condition de surface (pression non hydrostatique nulle à la surface libre) et la projection verticale qui calcule phi ; leur écriture exacte est à recopier de [S10] et [S24], pas de cette note.

SWASH résout les équations de Saint-Venant non linéaires avec pression non hydrostatique sur des couches qui suivent le terrain ; la pression est séparée en partie hydrostatique et non hydrostatique, le pas de temps suit une méthode de projection, et l'équation de pression est résolue par BiCGSTAB ; le manuel conseille d'envisager un préconditionnement ILU notamment au-delà de 20 couches, ainsi que pour des ondes hautes ou très courtes et des fonds raides [S11]. NHWAVE résout Navier-Stokes incompressible en coordonnées sigma ; ses équations sont établies par Ma et al. [S25, relevé indirect].

**Hypothèses** : surface libre univaluée ; nombre fixe de couches (SWASH) ou couches lagrangiennes sur la verticale (Basilisk) ; fermeture de turbulence k-epsilon verticale disponible dans SWASH [S11]. **Traite** : profils verticaux de vitesse ; ondes dispersives (selon la table 5.1 du manuel de SWASH, l'erreur relative sur la célérité normalisée reste au plus de 1 % pour k d <= 7,7 avec deux couches équidistantes et k d <= 16,4 avec trois ; avec une couche, 1 % jusqu'à k d = 0,5 et 3 % jusqu'à 2,9 [S11]) ; écoulements autour de petits ouvrages hydrauliques et ondes de crue en rivière [S11]. **Ne traite pas** : jets, nappes décollées, surfaces repliées. **Coût relatif au 2D** : non chiffré dans les sources lues ; il croît avec le nombre de couches et avec le coût du solveur de pression [S12, hypothèse]. Une prépublication qui n'applique la correction non hydrostatique que là où elle compte annonce environ 40 % de coût en moins sur des scénarios de type tsunami, par rapport à son propre calcul non hydrostatique appliqué à tout le domaine [S13] : c'est une piste de réduction, pas un chiffre du rapport au 2D.

### 2.4. Ce que change le solveur de pression

Le 2D du produit est explicite sur grille uniforme : chaque maille se met à jour à partir de ses voisines, ce qui se prête au parallélisme et à la carte graphique (la mesure en reste à faire, essai de D5). Les trois familles ci-dessus, dans leur forme classique, ajoutent à chaque pas de temps un système linéaire global (elliptique) pour la pression ou pour la vitesse. C'est une autre classe numérique : il faut une bibliothèque d'algèbre creuse, un critère d'arrêt, et une preuve que le résultat ne dépend pas du nombre de fils (plan D4a, risques). Sur carte graphique, un solveur itératif global se porte moins bien qu'un schéma local [hypothèse], et aucune source lue ne mesure ce surcoût pour ces familles. La littérature offre deux pistes, sans chiffre de coût lu. La relaxation hyperbolique de Serre-Green-Naghdi supprime le système global [S5]. Les relaxations par colonnes accélérées par multigrille de Basilisk [S10, relevé indirect] sont une stratégie de résolution du problème couplé : la projection relie toujours les colonnes entre elles, et le schéma multicouche ne devient pas local pour autant [S26]. Une implémentation sur carte graphique d'un schéma de projection et correction a été publiée en 2018 pour le modèle non hydrostatique moyenné de Yamazaki et al. [S23] ; elle ne porte pas sur le modèle VAM de la section 2.2. Tout coût relatif reste à mesurer à précision comparable.

### 2.5. Synthèse de la branche A

| Famille | Verticale | Système global par pas | Coût relatif au 2D | Code ouvert de référence | Compatible grille uniforme |
|---|---|---|---|---|---|
| Serre-Green-Naghdi | Vitesse uniforme | Oui (forme classique) ; non (relaxation hyperbolique) | Non chiffré | Aucun identifié dans cette note | Oui [hypothèse] |
| VAM | Vitesse linéaire, pression à deux paramètres | Oui (étape implicite) | Non chiffré (ni face au 2D, ni face à Serre-Green-Naghdi) | Aucun identifié dans cette note | Oui [hypothèse] |
| Multicouche | N couches | Oui (projection) | Non chiffré, croît avec N | SWASH (GNU GPL [S11]), Basilisk (GPL v3, fichier de licence lu), NHWAVE (licence non vérifiée) | Oui [hypothèse] ; maillages propres à chaque code non relevés |

### 2.6. Mesures de laboratoire publiées en fichiers

| Jeu | Contenu | Licence et taille | Statut |
|---|---|---|---|
| Ressauts sur fond irrégulier, Zenodo 10581318 | Canal de 15 m sur 0,405 m, obstacle gaussien, 8 essais permanents et 8 transitoires ; surface libre dans tous les essais, pression au fond par piézomètres dans les essais permanents ; déjà utilisé pour un modèle de type Boussinesq et un modèle VAM variationnel [S14] | CC BY 4.0, un fichier de 2,5 Go [S14] | Source consultée |
| VAMONOS, déversoirs, Zenodo 5062775 | Canal de 15 m, section 0,5 m sur 0,5 m, neuf géométries de déversoir, chacune en deux régimes (dénoyé et partiellement noyé selon la notice), débit voisin de 30 l/s ; hauteurs d'eau sur environ 125 points ; pas de vitesses [S15] | CC BY 4.0, 1,3 Go dont 1,4 Mo de données traitées [S15] | Source consultée |
| Obstacles en série, Zenodo 16210418 | Écoulements turbulents sur séries d'obstacles (gaussien, log-normal, dune) [S16] | CC BY 4.0, total affiché 2,5 Go [S16] | Relevé indirect |

La pression au fond mesurée sur l'obstacle gaussien est l'observable la plus directement liée à l'hypothèse que la branche A lève : c'est elle qui sépare un modèle hydrostatique d'un modèle non hydrostatique, au-delà de la seule surface libre.

## 3. Branche B : CFD 3D à surface libre, essai de recherche borné (D4b)

### 3.1. Volume de fluide eulérien avec projection (VOF)

**Équations** (forme générale, incompressible, deux phases eau et air ; écriture standard non recopiée d'une source, à faire relire) :

    div(u) = 0
    d/dt(rho u) + div(rho u u) = -grad(p) + div(mu_eff (grad u + grad u^T)) + rho g
    d/dt(alpha) + div(alpha u) = 0
    rho = alpha rho_eau + (1 - alpha) rho_air,  mu de même

alpha est la fraction volumique d'eau dans la maille ; mu_eff ajoute la viscosité turbulente d'un modèle moyenné (RANS). Avec div(u) = 0, l'advection de alpha entraîne la conservation de la masse du mélange, d/dt(rho) + div(rho u) = 0 [S26]. La loi de viscosité du mélange (ici linéaire en alpha, hypothèse) et la fermeture RANS (modèle et lois de paroi) restent à définir dans la fiche de recherche de D4b. La tension superficielle est négligée à l'échelle d'un ouvrage [hypothèse]. La pression se calcule par une équation de Poisson à chaque pas (méthode de projection) ; dans OpenFOAM, le solveur interFoam traite deux phases incompressibles immiscibles avec l'algorithme PIMPLE et une pression diminuée de sa part hydrostatique, p_rgh [S17] ; son traitement de l'interface (limiteur MULES, terme de compression) est un relevé indirect.

**Hypothèses** : fluide incompressible, modèle de turbulence moyenné, maillage 3D qui résout la zone d'intérêt. **Traite** : géométrie quelconque, jets, nappes décollées, écoulements sous vanne, surface multivaluée. **Ne traite pas** sans modèle supplémentaire : entraînement d'air fin, cavitation (hors produit, section 5.2 de `PRODUCT.md`). **Coût relatif au 2D** : non chiffré. L'intervalle de 10^6 à 10^8 mailles parfois avancé pour un cas d'ouvrage est une estimation sans cas, sans géométrie et sans critère de résolution [S12, hypothèse] : il ne vaudra quelque chose qu'une fois rattaché au cas pré-enregistré de D4b et à un critère de résolution (lot D4b-1). Chaque pas comporte un solveur de Poisson 3D et un modèle de turbulence. **Compatibilité** : rien à partager avec le schéma 2D explicite, sauf la bibliothèque d'algèbre creuse que D4a aura choisie (plan D4b, lot D4b-2). **Code de référence** : OpenFOAM, interFoam [S17].

### 3.2. Particules lissées (SPH)

**Équations** (forme générale de la variante faiblement compressible, hypothèse à vérifier dans la documentation du code retenu) : pour chaque particule, Dv/Dt = -grad(p)/rho + g + termes visqueux ; Drho/Dt = -rho div(v) ; une loi d'état relie p et rho, de sorte qu'aucune équation de Poisson n'est résolue. DualSPHysics, code ouvert sous licence LGPL, calcule sur cartes graphiques NVIDIA (une ou plusieurs) et sur processeur, propose des formulations de diffusion de densité, des intégrateurs de Verlet et symplectique, et des conditions d'entrée et de sortie [S18].

Ce modèle continu est un point de départ cohérent [S26], mais il ne dit rien des performances : avant toute comparaison, il faut fixer la convention de pression de la loi d'état, la célérité numérique (qui borne le pas de temps et la compressibilité tolérée) et les conditions aux frontières du domaine. **Traite** : surface libre violente, impacts. **Limites connues** : régimes permanents longs, conditions d'entrée et de sortie, bruit de pression [S12, hypothèse ; plan D4b]. **Coût relatif au 2D** : non chiffré. **Compatibilité** : schéma explicite, donc naturellement adapté à la carte graphique ; aucune structure partagée avec la grille uniforme du 2D.

### 3.3. Pourquoi le produit borne cette branche

Le produit écarte la CFD 3D généraliste : chantier d'une tout autre ampleur, qui absorberait le projet (F-LOC-005). Il ne garde qu'un cas d'ouvrage (évacuateur ou écoulement sous vanne) au palier « horizon », sans objectif chiffré tant que le zoom local n'est pas prouvé (`PRODUCT.md`, section 1.5). Trois raisons techniques s'y ajoutent : la branche B ne réutilise ni le schéma ni les tests du 2D ; la taille d'un cas utile approche la limite d'une machine sans dépense (plan D4b, risques) ; un résultat de recherche lu comme un résultat qualifié contredirait la constante 3. D'où la forme de D4b : une question, un cas de laboratoire publié, des critères pré-enregistrés, une boîte de temps, un statut de recherche sur chaque sortie.

## 4. Alimentation par le 2D, dans un seul sens

**Ce qu'il faut reconstruire.** Le 2D fournit à l'entrée du domaine local une hauteur et un débit moyennés sur la verticale. Ces moyennes ne déterminent ni le profil vertical de vitesse ni la distribution de pression : tout ce qui va au-delà est une hypothèse de raccord [S26]. Il faut distinguer, pour chaque formulation, les données à imposer à la frontière et les variables qui se calculent. Les variables de pression obtenues par une projection ou par une fermeture (p_nh de Serre-Green-Naghdi, p1 et p2 du VAM, phi du multicouche, p du VOF) ne sont pas toutes des données indépendantes à imposer à l'entrée : la condition qui leur revient (sur la pression ou sur son gradient normal) fait partie de la formulation et reste à écrire. Les données cinématiques à reconstruire dépendent des modes entrants et de la fermeture choisie. Les candidates sont u1 et w2 pour le VAM, une vitesse par couche pour le multicouche, un profil de vitesse et des grandeurs turbulentes (énergie et dissipation, par exemple) pour un VOF avec une fermeture turbulente qui les demande. La reconstruction d'un profil à partir d'une moyenne n'est pas unique (profil uniforme, loi logarithmique ou loi puissance calée sur le frottement du 2D) ; son effet doit être mesuré, pas supposé [S19, hypothèse ; plan D4a, lot D4a-5].

**Condition de validité de l'interface.** En régime fluvial, pour Saint-Venant, une caractéristique remonte l'écoulement : le niveau à l'entrée dépend de ce qui se passe à l'aval, donc de l'ouvrage que le modèle local calcule. Imposer à la fois niveau et débit venant du 2D est alors mal posé [S19]. Ce compte des caractéristiques hydrostatiques (u_n plus ou moins c) ne suffit pas pour les modèles locaux : un modèle dispersif, ou un VOF dont la pression vient d'une équation elliptique, propage l'information différemment, et sa causalité à l'interface n'est pas garantie par ce compte [S26]. Pour Saint-Venant, la [fiche 1D](models/saint-venant-1d.md), section 7, propose une interface torrentielle, éventuellement en aval d'un contrôle dénoyé. Elle exige aussi de vérifier la remontée des perturbations et la compatibilité des flux. Pour les modèles locaux, ces placements sont des **candidats à tester**. Leur nécessité ne découle pas de Saint-Venant. Il faudra déterminer les modes entrants du système retenu, fermer les conditions de pression et mesurer l'effet des ondes réfléchies et des profils reconstruits. Placer l'interface « assez loin » de l'ouvrage, même quand le 2D représente déjà l'effet de l'ouvrage par une loi, n'est recevable qu'avec un essai de sensibilité (déplacer l'interface, ou comparer à un calcul de référence) qui donne une erreur chiffrée [S26].

**Ce que fait l'état de l'art.** Les constats qui suivent relèvent de la recherche datée du 29 décembre 2026 et de son périmètre (moteur généraliste, sans bases payantes, plusieurs dépôts inaccessibles) [S2] ; les travaux positifs cités sont des pistes à vérifier pour chaque solveur, pas des garanties. Les couplages 2D vers 3D relevés sont à double sens. FLOW-3D HYDRO définit des blocs « eau peu profonde » et « 3D » dans une même simulation, adjacents ou emboîtés, et le bloc 3D renvoie des informations au bloc 2D [S20]. Mintgen et Manhart (2018) couplent dans les deux sens un Saint-Venant 2D et un RANS 3D, et valident contre les calculs purs [S21] ; leur méthode combine des conditions de Dirichlet et de Neumann selon le régime à l'interface [S21, relevé indirect]. Le modèle shallowInterFoamOL ajoute un recouvrement maille à maille, parce que le couplage d'origine ne laissait pas un ressaut remontant traverser l'interface en régime torrentiel [S22, relevé indirect]. La recherche de S2 n'a trouvé aucune source pour un modèle non hydrostatique en couches alimenté à sens unique par un calcul 2D d'inondation, ni, dans la fenêtre 2023-2026 qu'elle a considérée, pour un couplage 2D vers VOF à sens unique sur un évacuateur [S2, liste finale, points 3 et 4]. Aucune conclusion d'inexistence ne suit d'une fenêtre de recherche.

**Le prix du sens unique.** Le remous de l'ouvrage local ne remonte pas dans le 2D : si le 2D ne le représente pas déjà, les deux calculs divergent à l'interface. Une onde réfléchie par l'ouvrage sort du domaine local sans retour. Les contrôles à prévoir couvrent le bilan de volume à l'interface, le régime, la sensibilité à la position de l'interface et l'effet de la reconstruction. Le double sens est écarté (F-1D-004) tant que le sens unique n'est pas prouvé ; cette note ne plaide pas pour le rouvrir.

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
| K7 | Sensibilité à l'interface | Écart sur K1 à K3 entre deux profils reconstruits, et entre deux positions de l'interface | D4a-5 |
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
| S3 | Ressaut ondulé : gradient de pression sous les creux et les crêtes, exemples à Fr = 1,2 et 1,6, famille « proche du critique » pour 0,3 < Fr < 3 | https://staff.civil.uq.edu.au/h.chanson/undular.html | Source consultée |
| S4 | Hypothèses complètes de Serre-Green-Naghdi | Bonneton et al., J. Comput. Phys. 230, 2011, arXiv:1005.1586 | Relevé indirect |
| S5 | Équations classiques et relaxation hyperbolique de Serre-Green-Naghdi | Ranocha et Ricchiuto, arXiv:2408.02665 | Source consultée (forme à fond plat seulement) |
| S6 | Coût de la forme elliptique par rapport à Saint-Venant | Macca, Boscheri, Ricchiuto, arXiv:2510.07539 | Relevé indirect |
| S7 | Profils, équations et coût qualitatif du modèle VAM | Cantero-Chinchilla et al., Water 12(11):3232, 2020, https://www.mdpi.com/2073-4441/12/11/3232 | Source consultée |
| S8 | VAM : précision physique comparable à un modèle à deux couches ; effort de calcul annoncé semblable à Serre-Green-Naghdi, sans mesure dans le résumé | Escalante et al., J. Comput. Phys. 504:112882, 2024, https://www.sciencedirect.com/science/article/pii/S0021999124001311 | Relevé indirect (résumé lu par le contradicteur et par extrait de recherche) |
| S9 | Équations multicouches de Basilisk | https://basilisk.fr/src/layered/README | Source consultée |
| S10 | Projection verticale approchée et relaxations par colonnes accélérées par multigrille | Popinet, J. Comput. Phys. 418:109609, 2020 (résumé, hal-02365730) | Relevé indirect |
| S11 | SWASH : équations, projection, BiCGSTAB, ILU au-delà de 20 couches (commande SOLVER), table 5.1 de dispersion, applications, GNU GPL | https://swash.sourceforge.io/online_doc/swashuse/swashuse.html | Source consultée |
| S12 | Coûts estimés, limites de SPH, tailles de 10^6 à 10^8 mailles | Analyse de conception du projet (hors dépôt), non sourcée | Hypothèse |
| S13 | Correction non hydrostatique locale : environ 40 % de coût en moins sur des scénarios de type tsunami, par rapport au calcul non hydrostatique sur tout le domaine | Firdaus et Behrens, arXiv:2606.27562, https://arxiv.org/abs/2606.27562 | Source consultée (résumé) |
| S14 | Jeu de ressauts sur obstacle gaussien | https://zenodo.org/records/10581318 ; Scientific Data 11:313, 2024, DOI 10.1038/s41597-024-03135-0 | Source consultée (dépôt) ; relevé indirect (article) |
| S15 | Jeu VAMONOS sur déversoirs | https://zenodo.org/records/5062775 | Source consultée |
| S16 | Jeu d'obstacles en série | Zenodo 16210418 (notice lue, aucun article associé trouvé) | Relevé indirect |
| S17 | interFoam : deux phases, PIMPLE, p_rgh | https://doc.openfoam.com/2312/tools/processing/solvers/rtm/multiphase/interFoam/ | Source consultée |
| S18 | DualSPHysics : LGPL, cartes graphiques, entrées et sorties | https://dual.sphysics.org/ | Source consultée |
| S19 | Condition de validité d'une interface à sens unique ; reconstruction non unique | Raisonnement par les caractéristiques, détaillé dans la [fiche 1D](models/saint-venant-1d.md), section 7 | Hypothèse (raisonnement du projet, à relire par le contradicteur) |
| S20 | FLOW-3D HYDRO, blocs 2D et 3D, double sens | https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/ | Source consultée (pendant le relevé) |
| S21 | Mintgen et Manhart 2018, double sens, J. Hydraul. Res. 56(6) | http://www.iahr.org/library/infor?pid=4079 | Source consultée (résumé) ; relevé indirect (méthode) |
| S22 | shallowInterFoamOL, recouvrement | Thèse TUM, mediaTUM 1546649 | Relevé indirect |
| S23 | Implémentation sur carte graphique (2018) du modèle non hydrostatique moyenné de Yamazaki et al., schéma de projection et correction | Escalante, Morales de Luna, Castro, arXiv:1706.04551, https://arxiv.org/abs/1706.04551, DOI 10.1016/j.amc.2018.06.035 | Source consultée (résumé) |
| S24 | Conditions et intégration verticale du multicouche | Hayward et al., NHESS 22, 617, 2022, https://nhess.copernicus.org/articles/22/617/2022/nhess-22-617-2022.html, éq. 12 à 16 | Relevé indirect (cité par le contradicteur, non ouvert) |
| S25 | Équations de NHWAVE en coordonnées sigma | Ma, Shi, Kirby, Ocean Modelling, 2012, https://www1.udel.edu/kirby/landslide/models/ma-etal-om12.pdf | Relevé indirect (cité par le contradicteur, non ouvert) |
| S26 | Contrôles du contradicteur : ordre de grandeur de courbure, correction (k h)^2 / 3, signe de p_nh, coercivité, relation de dispersion de Serre-Green-Naghdi par calcul formel, profils VAM, crochets et retour hydrostatique du multicouche, conservation du mélange VOF, conditions d'interface | Relecture contradictoire des lots R-A1 et R-A2 (hors dépôt, `conception/essais/science/relecture-fiches/RELECTURE-FICHES.md`, section 5) | Source consultée (rapport) ; calculs refaits par le contradicteur, non par cette note |
| S27 | Disparition du ressaut ondulé entre Fr = 1,5 et 2,9 selon les essais | Chanson et Montes, 1995 | Relevé indirect (extrait de recherche) |

Vérification : rédaction initiale par Claude Opus, deux relectures de Codex (GPT-6) le 29 décembre 2026. Codex a repris la portée du critère de causalité après la [deuxième relecture](../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt). Pour cette reprise, second fournisseur : non disponible (V4). Nouvelle vérification indépendante en attente.
