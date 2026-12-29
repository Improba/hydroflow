# Constats du lot R-A1

## Positivité et condition CFL

La proposition 2.2 d'Audusse et al. suppose que le flux homogène $\mathcal F$ préserve la non-négativité **par interface**. Pour une vitesse numérique $\sigma(U_i,U_{i+1})\ge0$, cela signifie que la condition (2.29)

$$\sigma(U_i,U_{i+1})\,\Delta t\le \min(\Delta x_i,\Delta x_{i+1})$$

entraîne les deux inégalités (2.30)

$$h_i-\frac{\Delta t}{\Delta x_i}(\mathcal F^h(U_i,U_{i+1})-h_i u_i)\ge0,
\qquad
h_{i+1}-\frac{\Delta t}{\Delta x_{i+1}}(h_{i+1}u_{i+1}-\mathcal F^h(U_i,U_{i+1}))\ge0.$$

Le résultat de la proposition est (2.31). Les deux flux $\mathcal F^h$ ci-dessus sont évalués sur les états reconstruits, tandis que les termes $h_i u_i$ et $h_{i+1}u_{i+1}$ restent cellulaires. La condition (2.32) donnée exactement dans l'article est

$$\boxed{\sigma(U_{i+1/2,-},U_{i+1/2,+})\,\Delta t
       \le \min(\Delta x_i,\Delta x_{i+1}).}$$

C'est une borne par interface, avec le signe $\le$ et sans facteur $1/2$. La preuve transfère la positivité des états reconstruits aux hauteurs cellulaires en utilisant $1+u_i\Delta t/\Delta x_i\ge0$ et $1-u_{i+1}\Delta t/\Delta x_{i+1}\ge0$. Le choix de vitesse doit couvrir ces conditions quand il est utilisé pour reproduire cet argument. [Audusse et al., §2.2, p. 2056](https://publications.imp.fu-berlin.de/478/1/file_2004_siam.pdf#page=7).

**Mise à jour complète en 1D.** En notant $F_-^h,F_+^h$ les flux numériques gauche et droit, la hauteur du pas entier s'écrit

$$h_i^{n+1}=\tfrac12\left[h_i-\frac{2\Delta t}{\Delta x_i}(q_i-F_-^h)\right]
+\tfrac12\left[h_i-\frac{2\Delta t}{\Delta x_i}(F_+^h-q_i)\right].$$

Appliquer (2.31) à chaque terme avec $2\Delta t$ donne, sur une grille uniforme, la borne suffisante $\Delta t\max_f\sigma_f/\Delta x\le1/2$ pour la cellule entière. C'est cette distinction qui motive la CFL de 0,45 dans le prototype. La vitesse majorante inclut les états cellulaires, y compris si un état reconstruit est sec. Cette décomposition est dérivée ici.

**Déduction pour Euler 2D non fractionné.** Soient $A_i=\Delta x\Delta y$ l'aire et $\ell_f$ la longueur d'une des quatre faces. Les flux sont pris selon la normale sortante $\mathbf n_f$. Le flux physique de masse $q_{i,f}=h_i\mathbf u_i\cdot\mathbf n_f$ vérifie $\sum_f\ell_f q_{i,f}=0$. Avec des poids $\omega_f>0$ de somme 1, la mise à jour s'écrit

$$h_i^{n+1}=\sum_f\omega_f\left[h_i-
\frac{\Delta t\,\ell_f}{A_i\omega_f}\left(F_{i,f}^h-q_{i,f}\right)\right].$$

Si la reconstruction suivant chaque normale satisfait l'inégalité unilatérale et si $\sigma_f$ est une majoration admissible sur la face, chaque crochet est positif ou nul pour $\Delta t\,\ell_f\sigma_f\le A_i\omega_f$. Des poids égaux donnent $4\Delta t\,\ell_f\sigma_f\le A_i$ sur chacune des quatre faces, soit une CFL de face au plus $1/4$ lorsque la maille est carrée et qu'on emploie la même vitesse majorante partout. Avec des poids proportionnels à $\ell_f\sigma_f$, on obtient la condition suffisante locale

$$\frac{\Delta t}{A_i}\sum_f\ell_f\sigma_f\le1.$$

Les faces de vitesse nulle se traitent par limite, ou avec un poids positif si la somme laisse une marge. Avec $a_x,a_y$ qui majorent les vitesses des deux faces par direction, on retrouve $2\Delta t(a_x/\Delta x+a_y/\Delta y)\le1$. Ces bornes sont des déductions pour le bilan de masse d'un schéma 2D du premier ordre avec source de masse nulle.

**Borne propre au flux HLL utilisé.** Sur une face orientée de gauche à droite, le flux de masse s'écrit $F^h=A_Gh_G^*-A_Dh_D^*$, avec

$$A_G=\frac{s^+(u_G-s^-)}{s^+-s^-}\in[0,s^+],
\qquad A_D=\frac{(-s^-)(s^+-u_D)}{s^+-s^-}\in[0,-s^-].$$

Les bornes viennent de $s^-\le u_{G,D}\le s^+$ sur les côtés mouillés. Pour un côté sec, son produit avec $h^*=0$ est nul, et pour deux côtés secs le flux est nul. Comme $h^*\le h_i$, un budget direct des sorties suffit pour les deux reconstructions. En 1D, la condition suffisante est $\Delta t(s^+_{i+1/2}-s^-_{i-1/2})/\Delta x\le1$. En 2D, en orientant chaque face vers l'extérieur de la maille, c'est $\Delta t\sum_f\ell_f s^+_f/A_i\le1$. Ce budget peut être moins restrictif que le majorant symétrique précédent. Les déductions sont en arithmétique exacte. [Chen et Noelle, équations (2.19)-(2.21) et (3.36)](https://archive.ymsc.tsinghua.edu.cn/pacm_download/601/11911-SINUM-2017-Chen.pdf#page=1).

## Pièges numériques

- **Vitesses d'onde et vide.** Le HLL reprend les estimations de Chen et Noelle fondées sur les deux états reconstruits. Ces estimations servent au flux et à la positivité. Elles peuvent sous-estimer une vitesse physique du problème de Riemann. Par exemple, pour une eau initialement au repos contre le vide, l'estimation aval de (2.20) vaut $\sqrt{gh_L}$, alors que le bord de l'éventail de Ritter se déplace à $2\sqrt{gh_L}$. L'équation (2.4) associe au côté reconstruit la vitesse de sa cellule pour former $q^*=h^*u_i$. Lorsque $h^*=0$, l'état conservé est le vide. Le prototype prend alors zéro comme vitesse dans (2.20). L'argument d'Audusse portant sur $1\pm u_i\Delta t/\Delta x_i$ requiert de garder la vitesse **cellulaire** dans la borne, car le côté reconstruit sec n'en porte plus la trace. [Chen et Noelle, équations (2.4) et (2.20)](https://archive.ymsc.tsinghua.edu.cn/pacm_download/601/11911-SINUM-2017-Chen.pdf#page=1) · [SWASHES v7, §4.1.2](https://arxiv.org/pdf/1110.0288v7).
- **Hauteur nulle et seuil.** Le solveur emploie le vide exact $h=q=0$ et conserve les hauteurs positives, aussi petites soient-elles. Une hauteur négative ou un débit dans une cellule exactement sèche déclenche une erreur. La marche de fond est un seuil géométrique de la reconstruction. L'unique seuil de détection, $5\times10^{-7}$ m, sert à mesurer le front de Ritter. À 800 mailles, son isovaleur se trouve à $7{,}3043$ m numériquement et à $7{,}6178$ m analytiquement. Le front sec exact est à $7{,}6577$ m et le bord de la dernière maille strictement positive atteint $9{,}9500$ m. Le profil diffusif donne donc à la fois un long précurseur de faible hauteur et un retard de l'isovaleur. À titre d'échelle, le retard mesuré vaut $0{,}3135$ m sur des mailles de $0{,}0125$ m.
- **Marche et pente.** Lorsque la marche descendante dépasse la hauteur aval, les deux reconstructions donnent les mêmes états HLL, dont une hauteur aval reconstruite nulle. En notant $d=z_G-z_D>0$, Audusse donne alors une source d'interface totale $gh_D^2/(2\Delta x)$, indépendante de $d$. Chen et Noelle y ajoute $gh_G(d-h_D)/\Delta x$. À hauteur constante et en régime de marche saturée, la part de la force exacte captée par Chen et Noelle vaut $1-h/(2d)$ et celle d'Audusse vaut $h/(2d)$. En raffinant à hauteur donnée, $d$ diminue et, tant que la marche reste saturée, l'avantage de Chen et Noelle sur ce terme diminue. À 200 mailles, deux mailles de la référence et quatre mailles de chaque profil calculé atteignent ou dépassent la marche. Cette évolution éclaire la remontée de l'erreur de Chen et Noelle sur les trois grilles, où interviennent aussi le flux et les variations spatiales de hauteur. [Delestre et al., critère (9)](https://www.numdam.org/item/CRMATH_2012__350_13-14_677_0.pdf#page=1) · [Chen et Noelle, §5.3](https://archive.ymsc.tsinghua.edu.cn/pacm_download/601/11911-SINUM-2017-Chen.pdf#page=1).

## Résultats et portée

Les deux reconstructions coïncident bit à bit pour les ruptures sur fond plat. Les minima sur tous les pas valent $10^{-3}$ m pour Stoker et 0 pour Ritter. Le volume final par unité de largeur s'écarte du volume initial d'au plus $1{,}8\times10^{-18}$ m². L'ordre est mesuré sur des moyennes de maille à partir des erreurs $L^1$ intégrées.

| Cas à 800 mailles | $L^1(h)$ en m² | $L^1(q)$ en m³/s | Ordre de $h$, 400 à 800 | Ordre de $q$, 400 à 800 |
| :-- | --: | --: | --: | --: |
| Stoker | $1{,}0120\times10^{-4}$ | $1{,}6688\times10^{-5}$ | 0,747 | 0,704 |
| Ritter | $1{,}1684\times10^{-4}$ | $2{,}1656\times10^{-5}$ | 0,687 | 0,670 |

Le choc de Stoker est à $6{,}259780$ m et son estimation est à $6{,}257957$ m sur 800 mailles. Les deux erreurs intégrées diminuent à chaque raffinement dans les deux cas. Les ordres observés sur ces solutions comportant un choc ou un front humide-sec restent inférieurs à un.

Pour la lame mince, la moyenne de référence sur 3 m vaut $0{,}9780$ mm, et le débit unitaire exact est $0{,}002$ m²/s partout. Le débit moyen calculé vaut $0{,}002$ m²/s dans les six simulations, avec une erreur $L^1(q)$ au plus $1{,}30\times10^{-16}$ m³/s. Les états à 9 s et 10 s coïncident bit à bit dans les six simulations. Les résidus finaux maximaux en hauteur et débit sont inférieurs à $9\times10^{-17}$ dans leurs unités respectives. L'écart maximal entre les deux quadratures de la référence est de $8{,}8\times10^{-14}$ m.

| Mailles | Marche en mm | Hauteur moyenne Audusse en mm | Hauteur moyenne Chen et Noelle en mm | $L^1(h)$ Audusse en m² | $L^1(h)$ Chen et Noelle en m² | Rapport des erreurs |
| --: | --: | --: | --: | --: | --: | --: |
| 50  | 12,60 | 2,2353 | 0,9894 | $3{,}7721\times10^{-3}$ | $8{,}6935\times10^{-5}$ | 43,4 |
| 100 | 6,30  | 1,8726 | 1,0262 | $2{,}6839\times10^{-3}$ | $1{,}5641\times10^{-4}$ | 17,2 |
| 200 | 3,15  | 1,5433 | 1,1171 | $1{,}6968\times10^{-3}$ | $4{,}1824\times10^{-4}$ | 4,1 |

L'augmentation de l'erreur de Chen et Noelle sur cette série est conservée. Le cas torrentiel de Bernoulli isole l'accélération gravitaire. Il a un débit uniforme et une hauteur variable. Une hauteur et un débit tous deux uniformes sur une pente non nulle exigeraient un terme opposé à la gravité, absent du prototype.

L'essai confirme la limitation d'Audusse sur une pente lisse sous-résolue et mesure le gain de Chen et Noelle en régime stationnaire. Un contrôle ponctuel d'un lac au repos avec des cellules sèches, sur cinq mailles jusqu'à 2 s, a donné des écarts maximaux de $4{,}1\times10^{-14}$ m et $4{,}3\times10^{-15}$ m²/s sur les deux reconstructions. La borne CFL établit la positivité en arithmétique exacte sous ses hypothèses. La série numérique ne permet pas de conclure sur un taux asymptotique de la lame mince, sur une inégalité d'entropie entièrement discrète, sur la sélection d'une solution derrière un ressaut de fond abrupt, ni sur un moteur 2D complet. La section 2.2 d'Audusse et al. donne d'ailleurs un contre-exemple à une inégalité d'entropie entièrement discrète pour leur schéma.

**Recommandation.** Pour une lame torrentielle en descente dont les hauteurs sont de l'ordre de la marche de fond par maille ou plus faibles, je retiens Chen et Noelle. Sur les trois grilles testées, son erreur intégrée en hauteur est de 4,1 à 43,4 fois plus faible, à précision comparable sur le débit. Audusse reste le témoin de comparaison. Le front sec reste une réserve pour le couple HLL et volumes finis d'ordre 1 dans les deux reconstructions.

## Reproduction

Depuis ce dossier, avec Bash et l'interpréteur fourni.

```bash
mkdir -p resultats
set -o pipefail
( set -e
  ../.venv/bin/python -B cas_ruptures.py
  ../.venv/bin/python -B cas_lame_mince.py
) 2>&1 | tee resultats/journal.txt
```
