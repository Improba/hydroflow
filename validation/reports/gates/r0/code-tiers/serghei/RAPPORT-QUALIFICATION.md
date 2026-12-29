# Rapport de qualification de SERGHEI-SWE v2.1.0 (lot R-B3)

Date : 29 décembre 2026. Verdict final : **non qualifié** (niveau 3, section 9, échoué lui aussi). Le niveau 1 (lac au repos) passe, les deux témoins négatifs échouent comme prévu, mais le niveau 2 (Ritter) échoue sur 2a et 2b. Les tolérances de `TOLERANCES-AVANT-EXECUTION.md` n'ont pas été modifiées ni déplacées. Tous les chiffres viennent de `sorties/qualification.json`, produit par `sorties/erreurs.py`.

## 1. Identifiants figés

| Élément | Valeur |
|---|---|
| Image de base | `debian:12@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6` |
| SERGHEI | `https://gitlab.com/serghei-model/serghei`, étiquette `v2.1.0` (objet d'étiquette annotée `8173d1ad1df9794383a53ca7276f9be62b10c547`), commit `f2e81b8562429f454310cabf5a8b5c381993bd2b` |
| Sous-module Kokkos | `6ecdf605e0f7639adec599d25cf0e206d7b8f9f5` |
| Sous-module PnetCDF | `7edaabf9d620204bdf477aee556db166b1a4dded` (inclus mais non utilisé : le CMake emploie le paquet système) |
| Sous-module KokkosKernels | `32aa75a8f20ca88df64bde421c335b9fa6f68397` non initialisé (inutile pour le module d'eaux peu profondes) |
| Cas d'essai | `https://gitlab.com/serghei-model/serghei_testcases`, commit `3e009188b35708d67159c2024a09305413575cd7`, vérifié par `git rev-parse HEAD` dans l'image (archive Zenodo non employée, le commit étant présent dans le dépôt) |
| Image construite | `hydroflow-oracle-serghei:2.1.0`, identifiant `sha256:2ca3adf972040b67bd42a9696e24a231132c866651cf5268c583c960581cc6cf`, 5,25 Go (dont 3,4 Go de cas d'essai et 0,9 Go de sources et de compilation de Kokkos), étiquettes `project=hydroflow`, `lot=R-B3` |
| Chaîne d'outils | g++ 12.2.0, CMake 3.25.1, OpenMPI 4.1.4, libpnetcdf 1.12.3 (paquets Debian 12 du jour de construction, non épinglés par version : l'épinglage porte sur le digest de la base et sur les dépôts) |
| Backend | Kokkos OpenMP + Serial, CPU, Release |

Aucune archive Zenodo n'a été téléchargée, donc aucun MD5 à vérifier ; l'empreinte des sources est l'identifiant de commit git. La version v2.1.0 s'est construite et a accepté les entrées publiées du premier coup : le repli sur la v1.0 n'a pas eu lieu.

## 2. Reconstruire et rejouer

```
cd "${SERGHEI_WORKDIR:?dossier de travail hors dépôt, à fournir}"
docker build -f image/Dockerfile --label project=hydroflow --label lot=R-B3 -t hydroflow-oracle-serghei:2.1.0 image/
# entrées du niveau 1 : copiées depuis /opt/testcases de l'image dans cas/n1_lac_repos (input + ReferenceData)
docker run --rm --network none --label project=hydroflow --label lot=R-B3 hydroflow-oracle-serghei:2.1.0 \
  tar -C /opt/testcases/ShallowWater/SWASHES/steady_state/bumps/rest/emerged -cf - input ReferenceData | tar -C cas/n1_lac_repos -xf -
sorties/lancer.sh cas/n1_lac_repos/input sorties/n1 2
python3 cas/generer.py cas/n2_ritter_1000/input 1000 0.005 0.0 1e-6 0.5
python3 cas/generer.py cas/n2_ritter_10000/input 10000 0.005 0.0 1e-6 0.5
sorties/lancer.sh cas/n2_ritter_1000/input sorties/r1000 2
sorties/lancer.sh cas/n2_ritter_10000/input sorties/r10000 4
sorties/sensibilites.sh        # variantes informatives et bonus Stoker
.venv/bin/python -I sorties/erreurs.py   # (venv de essais/science, avec netCDF4)
```

`sorties/lancer.sh` lance le conteneur avec `--network none --rm`, utilisateur 1000, seul le dossier de travail monté, `nice -n 10`. Le code ne refuse pas un dossier de sortie existant : il faut le supprimer avant de relancer. Le réseau n'a servi que pendant `docker build`.

## 3. Résultats

### Niveau 1 : lac au repos avec bosse émergée, 1000 mailles (entrées publiées, intactes)

| Grandeur | Publié | Obtenu | Tolérance | Verdict |
|---|---|---|---|---|
| Linf cote de surface (mailles mouillées, t = 1000 s contre t = 0) | 0,0 m | 0,0 m | <= 1e-12 m | passe |
| Linf débit unitaire h u | 0,0 m²/s | 0,0 m²/s | <= 1e-12 m²/s | passe |
| Info : cote de surface contre `ReferenceData/swashes-output.dat` | sans objet | 2,42e-4 m | aucune | informatif |

Le dernier écart vient de la comparaison à une colonne de référence arrondie ou évaluée autrement que le MNT discret ; il n'est pas dans la tolérance et n'a pas été creusé. Les entrées sont à 1000 x 4 mailles, bords réflectifs, CFL 0,5.

### Niveau 2 : Ritter (hL = 0,005 m, hR = 0, L = 10 m, x0 = 5 m, T = 6 s, sans frottement)

| Grandeur | Publié | Obtenu | Tolérance | Verdict |
|---|---|---|---|---|
| 2a : L1(h) non pondéré, 1000 mailles | 0,00396 m | 0,010122 m | écart relatif <= 15 % | **échec** (écart relatif 155,6 %, facteur 2,56) |
| Info : L1(h) non pondéré, 10 000 mailles | 0,00068 m | 0,023957 m | aucune | informatif (facteur 35) |
| 2b : taux, convention de l'article (log10 du rapport des sommes non pondérées) | 0,76 (0,765 recalculé des deux L1 publiés) | -0,374 | 0,76 ± 0,10 | **échec** |
| 2b : taux, L1 pondérée par dx (= variante normalisée par n, identiques) | 0,76 | 0,626 | 0,76 ± 0,10 | **échec** (écart 0,134) |

Lecture de ces nombres. La somme non pondérée de l'erreur croît avec le raffinement (elle est de l'ordre de n fois l'erreur moyenne) ; les deux L1 publiés, eux, décroissent d'un facteur 5,8, ce qui ne peut pas être une somme non pondérée d'un schéma d'ordre 1 : le taux publié de 0,76 est donc cohérent avec log10(0,00396/0,00068) mais ne correspond pas, à ma lecture, à une somme brute au sens de l'équation A3 sur les sorties que ce code produit. Je ne peux pas établir la définition exacte de l'article. Sur la variante pondérée, notre taux (0,626) est un taux de convergence plausible pour un choc/raréfaction d'ordre 1, proche du 0,76 publié sans l'atteindre dans la tolérance. Les variantes « pondérée » et « normalisée par n » sont mathématiquement identiques (facteur constant L, qui disparaît dans le rapport). Les L1 pondérées sont 1,012e-4 m² (1000 mailles) et 2,396e-5 m² (10 000 mailles).

Aucune autre norme du tableau 3 n'a été exigée. Conservation de la masse : écart relatif < 1e-12 aux deux maillages. Dispersion entre les 4 lignes transversales : 0 exactement. Instant de sortie : t = 6,0 s exactement.

Point à rapprocher de la remarque écrite avant exécution : le contradicteur donnait 0,0093 m en somme non pondérée à 800 mailles ; notre 0,0101 m à 1000 mailles en est très proche. Le code tiers et l'oracle du contradicteur concordent donc entre eux, et c'est la valeur publiée qui s'en écarte d'un facteur 2,5 à 2,6. Cela suggère que la définition ou la configuration de l'article n'est pas celle que nous avons reconstituée, sans que je puisse le prouver.

### Paramètres choisis (non écrits dans l'article ou non fournis : aucun fichier Ritter dans les cas d'essai)

| Paramètre | Valeur retenue a priori | Remarque |
|---|---|---|
| CFL | 0,5 | maximum documenté |
| Bords extérieurs | REFLECTIVE | sans effet : les ondes n'atteignent pas les parois en 6 s (variante TRANSMISSIVE : L1 identique au chiffre près) |
| Largeur transversale | 4 mailles (4 dx), parois réflectives | dispersion transversale nulle |
| Seuil sec (`dryDepth`) | 1e-6 m | choisi avant exécution ; 1e-3 m (valeur des cas d'exemple) est inadapté : hL = 5e-3 m |
| Mailles | centres à (i + 0,5) dx, domaine [0, L], hL pour x < x0 (barrage sur une face) | |
| Sortie | une écriture à t = 6 s | |
| Exacte | Ritter aux centres de mailles, g = 9,81 | formule de l'énoncé |

Variantes informatives (sans effet sur le verdict, L1 non pondéré, 1000 puis 10 000 mailles) : CFL 0,25 : 0,01137 puis 0,02900 ; CFL 0,45 : 0,01042 puis 0,02611 ; seuil sec 1e-9 : 0,00991 puis 0,01698 ; seuil sec 1e-3 : 0,1208 puis 1,169 (le seuil écrase la solution). Aucune variante ne ramène le L1 non pondéré vers 0,004. Ces variantes ne sont pas des réglages choisis après coup pour obtenir le verdict : le verdict repose sur la configuration a priori.

## 4. Témoins négatifs (doivent échouer : ils échouent)

| Témoin | Valeur | Tolérance | Résultat |
|---|---|---|---|
| Niveau 1 : surface décalée de 1 mm | Linf = 1,0e-3 m | <= 1e-12 m | échec, comme attendu |
| Niveau 2 : solution exacte avec barrage déplacé de 0,5 m contre l'exacte à 5 m, 1000 mailles | L1 non pondéré = 0,25 m, écart relatif à la valeur publiée 6213 % ; taux -1,0 (somme non pondérée) | 15 % ; 0,76 ± 0,10 | échec, comme attendu |
| Niveau 2 : sortie du code contre l'exacte déplacée | L1 non pondéré = 0,25 m | 15 % | échec, comme attendu |

## 5. Bonus informatif : Stoker (hL = 0,005, hR = 0,001), 1000 mailles

L1(h) non pondéré obtenu : 0,007957 m contre 0,00265 m publié (table A2) : facteur 3,0, sans tolérance. Même ordre de désaccord que pour Ritter. La solution exacte (hauteur du plateau 0,002539 m, vitesse 0,1273 m/s, choc à 0,2100 m/s) a été vérifiée sur la sortie du code (plateau et vitesse concordent). Une première version du script contenait une erreur dans l'équation du plateau (L1 de 0,199) : corrigée avant tout autre usage, la sortie du code étant inchangée.

## 6. Durées et tailles

Construction de l'image : 7 min 06 s (clonage des sources et des cas : environ 2 min ; Kokkos et SERGHEI avec `-j8`), 5,25 Go. Calcul (conteneur, 2 à 4 fils OpenMP, `nice -n 10`) : niveau 1 : 81 s ; Ritter 1000 mailles : 1,4 s ; Ritter 10 000 mailles : 31 s (CFL 0,5) ; Stoker : 2,7 s.

## 7. Difficultés

Aucune difficulté de construction. Le code refuse un dossier de sortie existant. Les cas d'essai ne contiennent pas d'entrée de Ritter : les fichiers sont écrits par `cas/generer.py` d'après l'énoncé. Le calcul du module a pris 80 s pour le lac au repos (1000 s simulées, pas de temps 0,0126 s).

## 8. Conclusion

Verdict : **non qualifié** pour les niveaux 2a et 2b, au sens des tolérances fixées avant exécution. Le niveau 1 et les témoins sont corrects : l'installation et la chaîne d'erreur fonctionnent. Le code est reproductible, conserve la masse et est du même ordre que l'oracle du contradicteur (0,0101 m à 1000 mailles contre 0,0093 m à 800 mailles, maillages différents), mais ne reproduit pas les valeurs publiées de Ritter (ni de Stoker, en informatif), et la définition de la norme ou de la configuration de l'article reste à établir. La décision de ce que cela signifie pour l'oracle (par exemple recourir aux fichiers d'entrée de l'article ou contacter les auteurs) revient au fil science.

## 9. Niveau 3 : fichiers de référence des auteurs (tolérances de `TOLERANCES-NIVEAU-3-AVANT-EXECUTION.md`, non modifiées)

Entrées rejouées sans aucune modification, copiées de l'image dans `cas/n3_dambreakX_4_1` et `cas/n3_dambreakX_step` (le second est le premier dossier de `Analytical/` par ordre alphabétique, hors `dambreakX_4_1`, qui porte une sortie de référence : `LakeAtRest1`, `LakeAtRest2`, `column`, `dambreakCircle` n'en ont pas, `dambreakX_step` a `output/output.nc`). Les grilles et les 11 instants de sortie (0 à 10 s) sont identiques à ceux des références ; la comparaison porte sur t = 10 s. Le débit est calculé comme h u et h v (le fichier porte u et v). Seuil : 1e-6 x max(h_ref) pour h, 1e-6 x max|q_ref| pour chaque composante du débit.

| Cas | max abs(h - h_ref) | Seuil h | max abs(hu - hu_ref) | Seuil hu | Témoin (+1e-5 x max h_ref) | Verdict |
|---|---|---|---|---|---|---|
| 3a `dambreakX_4_1` (1200 x 80, 10 s) | 1,427e-2 m | 4,0e-6 m | 8,54e-2 m²/s | 7,1e-6 m²/s | échoue, comme attendu | **échec** |
| 3b `dambreakX_step` (250 x 50, 10 s) | 1,917e-3 m | 9,48e-7 m | 4,37e-3 m²/s | 7,9e-7 m²/s | échoue, comme attendu | **échec** |

La composante hv est identiquement nulle dans les deux cas. Les écarts relatifs à max(h_ref) valent environ 0,36 % (3a) et 0,20 % (3b), soit 3 à 4 ordres de grandeur au-dessus du seuil : ce n'est pas du bruit d'arrondi. Je n'ai pas cherché la cause (version du code ayant produit les références, schéma modifié entre versions, ou configuration de compilation) et n'ai pas adapté le critère. Je note seulement que les fichiers de référence ne portent pas la version du code qui les a produits.

Libellé final selon le fichier de tolérances : le niveau 3 échoue, donc le code reste **« non qualifié »** et le repli du plan s'applique. Le libellé « niveau 1 réussi, niveau 2 échoué et conservé, niveau 3 réussi » ne s'applique pas.

### Recoupement avec l'oracle du contradicteur (informatif, sans tolérance)

| Cas | SERGHEI, L1(h) pondérée par dx, 1000 mailles | Oracle, 800 mailles | Rapport SERGHEI / oracle |
|---|---|---|---|
| Ritter | 1,0122e-4 m² | 1,168e-4 m² (relu dans `ritter.json` : mailles 800) | 0,867 |
| Stoker | 7,957e-5 m² | 1,012e-4 m² (valeur donnée par la demande) | 0,786 |

Les deux familles de flux (Roe augmenté contre HLL avec reconstruction hydrostatique) donnent donc des erreurs du même ordre, SERGHEI à 1000 mailles étant 13 % à 21 % plus petit que l'oracle à 800 mailles. Ces maillages étant différents, le rapport n'est pas un test de concordance ; avec une erreur décroissant en dx^0,65 environ, le passage de 800 à 1000 mailles explique à lui seul un facteur voisin de 0,87 pour Ritter.

## 10. Version 1.0 (repli prévu par le fichier de tolérances)

**Identifiants.** Archive Zenodo, record 7041423, fichier `serghei.zip` (38 160 125 octets), MD5 `a974cc21475fe3eaf89a0e174ffadcf2` vérifié deux fois (sur l'hôte après téléchargement par `curl` dans `telechargements/serghei-v1.0/`, puis dans le `Dockerfile` avant extraction, qui échoue si la somme diffère) ; SHA-256 `d46cc1b393104c363dcec465c002503341c32920638801684f88e19f884fcb25`. L'archive n'a jamais été extraite ni exécutée sur l'hôte (listée seulement). Elle ne contient pas Kokkos : le fichier `KokkosCore_config.h` livré indique `KOKKOS_VERSION 30601`, donc Kokkos 3.6.01 (dépôt `https://github.com/kokkos/kokkos`, étiquette `3.6.01`, commit `d19aab9981a2c447e832a7b4eb7b16992328fb14`). PnetCDF : paquet Debian 1.12.3 (l'archive n'en fournit pas non plus). Même base `debian:12@sha256:b67460db...fd9e6`. Image `hydroflow-oracle-serghei:1.0`, identifiant `sha256:d6c954a52044ac0759e25678e96c364634c1e68da437ef9e0370c5144bc724d4`, 1,15 Go, mêmes étiquettes `project=hydroflow`, `lot=R-B3`.

**Construction** (`image/Dockerfile.v1.0`, contexte `telechargements/serghei-v1.0/`) :
```
docker build -f image/Dockerfile.v1.0 --label project=hydroflow --label lot=R-B3 -t hydroflow-oracle-serghei:1.0 telechargements/serghei-v1.0/
sorties/lancer-v1.0.sh <entrées> sorties/v1.0/<nom> <fils>      # mêmes entrées que pour la v2.1.0
SERGHEI_PREFIX=v1.0 .venv/bin/python -I sorties/erreurs.py && .venv/bin/python -I sorties/erreurs.py
```
Durée : 2 min 28 s au total. Deux accrocs : le Makefile de Kokkos 3.6.01 exige l'outil `bc` (sans lui, la macro de version reste vide et la compilation échoue) ; les fichiers objets `.o` et `KokkosCore_config.*` livrés dans l'archive ont été supprimés avant compilation. `PNETCDF_PATH=/usr` pointe sur le paquet système. Calculs : niveau 1 : 132 s ; Ritter 1000 : 3,9 s ; Ritter 10 000 : 39 s ; dambreakX_4_1 : 14,9 s ; dambreakX_step : 2,4 s.

**Particularité de la v1.0.** L'axe `t` du fichier NetCDF contient l'indice de sortie (0, 1, 2, ...) et non le temps en secondes (par exemple [0, 1] au lieu de [0, 6] pour Ritter). Sans conséquence ici : les champs sont écrits aux mêmes instants que par la v2.1.0, et le script d'erreur utilise les instants physiques connus (6 s pour Ritter) ; le champ « t_final » du JSON pour la v1.0 est donc l'indice (1, 5 ou 10), à ne pas lire en secondes.

**Résultat principal : les sorties de la v1.0 et de la v2.1.0 sont identiques bit à bit** sur les mêmes entrées. Écart maximal (hauteur sur tous les instants, hauteur et débit hu au dernier instant) : 0,0 pour Ritter 1000 mailles, 0,0 pour dambreakX_4_1, 0,0 pour dambreakX_step. Le schéma n'a donc pas changé entre les deux versions (à compilateur et paramètres identiques) ; c'est le seul fait fort de cette section. Conséquence : tous les résultats de la v1.0 sont ceux de la v2.1.0, y compris les échecs des niveaux 2 et 3. Ni la version du code, ni sa construction ne sont en cause dans les écarts aux fichiers de référence et à l'article. Les références du commit 3e009188 n'ont donc pas été produites par un code dont le schéma diffère, du moins pas par un code dont la v1.0 diffère de la v2.1.0 ; la cause (autre compilateur, drapeaux d'optimisation, bibliothèque de threads, ou fichier produit par une autre version intermédiaire) reste ouverte, et je ne l'ai pas explorée.

### Tableau final par niveau (tolérances inchangées)

| Niveau | Critère | v2.1.0 | v1.0 |
|---|---|---|---|
| 1 | Linf surface et débit <= 1e-12 | 0 et 0 : passe | 0 et 0 : passe |
| 2a | L1(h) non pondéré Ritter 1000, écart relatif <= 15 % à 0,00396 | 0,010122 (156 %) : échec | 0,010122 (156 %) : échec |
| 2b | taux 0,76 ± 0,10 | -0,374 (article), 0,626 (pondéré) : échec | identique : échec |
| 3a | max abs(h - h_ref) <= 1e-6 max(h_ref), dambreakX_4_1 | 1,43e-2 contre 4e-6 : échec | identique : échec |
| 3b | idem, dambreakX_step | 1,92e-3 contre 9,5e-7 : échec | identique : échec |
| Témoin niveau 1 (+1 mm) | doit échouer | échoue | échoue |
| Témoin niveau 2 (barrage décalé de 0,5 m) | doit échouer | échoue | échoue |
| Témoins niveau 3 (+1e-5 max h_ref) | doivent échouer | échouent | échouent |
| Bonus Stoker 1000, L1 non pondéré (publié 0,00265) | informatif | 0,007957 | 0,007957 |

**Verdict par version.** v2.1.0 : **non qualifié** (niveau 1 réussi, niveau 2 échoué et conservé, niveau 3 échoué). v1.0 : **non qualifié**, mêmes motifs. Le libellé « qualifié sur fichiers de référence des auteurs » n'est atteint par aucune des deux versions, et le repli du plan s'applique.
