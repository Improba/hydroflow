# Lot R-B2, étape 2 · Contradiction scientifique

Les formules ont été écrites à partir de SWASHES v7 ou dérivées des équations de Saint-Venant de la consigne avant la lecture du README, des notes et des modules. Les pages indiquées sont celles du PDF de Delestre et al., arXiv:1110.0288v7. [Article consulté](https://arxiv.org/pdf/1110.0288v7)

## Verdicts

| Solution | Verdict | Emplacement et constat |
|---|---|---|
| `stoker` | Conforme à l'article | §4.1.1, p. 22-23. Accord sur les quatre états, les fronts et les moyennes. Choc admissible et dissipatif. |
| `ritter` | Conforme à l'article | §4.1.2, p. 23-24. Hauteur et débit suivent les formules. La vitesse en zone sèche est prise nulle. Au rivage, sa limite du côté humide vaut la vitesse du front. |
| `bump` | Conforme à l'article pour les trois régimes | §3.1.3-3.1.5, p. 8-10, équations (8) et (10). Charge de Bernoulli par branche, puis quantité de mouvement conservée au ressaut stationnaire de la pente aval. La condition aval du cas transcritique lisse est conditionnelle. |
| `macdonald` | Conforme aux équations mais différente de l'article par le coefficient `a4` du ressaut court | §3.2, p. 10-14, équation (11), §3.2.1, p. 10-11, équations (12) et (13), et §3.2.2, p. 12-14. Les quatre autres profils contrôlés suivent les expressions publiées. Pour le ressaut, le fond reste continu et les hauteurs sont conjuguées. |
| `uniform_flow` | Conforme aux équations, cas hors article | Dérivation à partir du bilan stationnaire de la consigne. À débit et hauteur constants, la pente équilibre exactement Manning. |
| `friction_decay` | Conforme aux équations, cas hors article | Dérivation à partir du bilan sur fond plat de la consigne. À hauteur constante, l'inverse de la norme de la vitesse croît linéairement dans le temps. Une conduite périodique convient. Des parois fermées aux extrémités seraient incompatibles avec le débit uniforme non nul. |
| `thacker_planar` | Conforme à l'article pour les champs | §4.2.2, p. 27, cas de la surface plane dans un paraboloïde, fond (17). Le disque de rayon constant se translate sur un cercle. La profondeur est tronquée au rivage. Le fichier du lot représente une période, contre trois dans l'article. |
| `thacker_radial` | Conforme aux équations et aux formules de l'article, avec un rayon initial différent de celui annoncé dans le texte | §4.2.2, p. 27-28, paraboloïde à symétrie radiale, équation (17) et figure 4. La vitesse normale du disque mobile est la limite de la vitesse du fluide. |
| `simple_wave` | Conforme aux équations, cas hors article | Dérivation par les invariants de Riemann du système de la consigne, avec le profil initial gaussien du cas. L'invariant droit suit ses caractéristiques jusqu'au déferlement vers 1,312856468 s. |

## Points signalés dans les notes

- **Racine de Stoker.** La raréfaction fournit `u_m = 2(sqrt(g h_l) - sqrt(g h_m))`. La relation de choc non élevée au carré fournit `u_m = (h_m - h_r) sqrt(g (1/h_m + 1/h_r)/2)`. Sur `h_r < h_m < h_l`, la première expression décroît et la seconde croît. Elles se croisent une seule fois. La racine retenue, `c_m ≈ 0,157832486707 m/s`, est bien la racine physique.
- **Condition aval de la bosse transcritique.** Le §3.1.4 prescrit 0,66 m tant que l'écoulement aval est fluvial. Le contrôle par Bernoulli donne environ 0,40578 m à l'état final et un nombre de Froude de 1,88982. Les deux caractéristiques sortent par l'aval dans cet état. La condition de hauteur ne s'y applique plus.
- **Coefficient `a4` de MacDonald.** L'expression de la hauteur conjuguée au ressaut fixe `a4 = (sqrt(28) - 1)/3 ≈ 1,43050087404306`. Avec la valeur imprimée 1,4305, le défaut relatif du flux de quantité de mouvement est de 4,78 × 10⁻⁷. Le recalcul est justifié. La répétition de `a1` devant les puissances quatre et trois et le facteur `(4/g)^(1/3)` du cas supercritique à débit 2,5 concordent avec la v7.
- **Constante de topographie de MacDonald.** L'équation (11) donne une pente. Intégrer depuis l'aval avec `z(L) = 0` fixe la constante libre. Pour le profil avec ressaut, fixer la même cote de part et d'autre donne un fond continu malgré la perte de charge. Le contrôle inclut la cote aval. Les CSV contiennent les moyennes de hauteur et de débit suivant l'interface, et le module expose la cote ponctuelle via `bed`.
- **Rayon `r0` de Thacker radial.** En posant `k = sqrt(1-A²)/(1-A cos(ωt))`, la hauteur mouillée vaut `h0(k - k² r²/a²)`. Son zéro donne `R = a/sqrt(k)`. Avec le `A` imprimé, `k(0) = a/r0`, donc `R(0) = sqrt(a r0) ≈ 0,894427 m` lorsque `r0 = 0,8 m`. Le module reproduit cette formule. Si le paramètre devait désigner le rayon physique initial, il faudrait prendre `A = (a⁴ - r0⁴)/(a⁴ + r0⁴)` en conservant la même phase. L'écart est éditorial pour ce lot, dont la référence suit les champs publiés.

## Contrôles numériques et données

Les valeurs ponctuelles et les cotes sont confrontées sur au moins 1 000 points pseudo-aléatoires à graine fixe par cas. Les intégrales indépendantes donnent les moyennes de hauteur et de débit. Les mailles coupées contiennent un saut initial, un choc, une rupture de pente ou un rivage lorsque le cas en comporte. Les trois cas entièrement lisses utilisent des mailles lisses. Les résidus conservatifs exploitent des différences centrées d'ordre quatre sur trois pas, avec un plancher d'arrondi. Les témoins altérés franchissent les seuils de résidu. [Sortie complète](REPORT.txt)

Les 15 CSV concordent avec les empreintes du manifeste. Deux ont été régénérés dans un dossier temporaire à partir des entrées en ligne de commande des modules. Ils sont identiques octet pour octet aux fichiers livrés.

| Fichier régénéré | SHA-256 commun |
|---|---|
| `macdonald_jump_100.csv` | `a5a68ed2c9269b86c69e11306155a7257c058e7e4444c2987917c305293ee48b` |
| `thacker_radial.csv` | `cb92c2e68edfd5a0106699caa3189a4b4ca9c17e2cb397882486c37bf2f9c7be` |

Accord du contradicteur : oui ; rôle : contradicteur ; modèle : GPT-6 ; périmètre : solutions analytiques de validation/references/analytic ; date : 2026-12-29.
