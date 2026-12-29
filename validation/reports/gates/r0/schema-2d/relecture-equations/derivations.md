# Dérivations du fil science, soumises au contradicteur

Auteur : fil science (Claude Fable), 29 décembre 2026. Rien ici n'est encore relu. Chaque énoncé est à confirmer, à réfuter par un contre-exemple, ou à corriger. Notations : maille `G` à gauche d'une face, `D` à droite ; `h*` hauteurs reconstruites ; `SG <= 0 <= SD` vitesses d'onde de la face dans le cas mixte ; `c = sqrt(g h*)`.

## D1. Positivité du flux de masse HLL en 2D non fractionné, limite CFL 1/2

Schéma : volumes finis d'ordre 1 sur grille cartésienne `dx`, `dy`, Euler explicite, flux de masse HLL (identique pour HLLC) appliqué aux états reconstruits `(hG*, uG)`, `(hD*, uD)` avec `0 <= h* <= h` de la maille, vitesses `SG <= min(uG - cG, uD - cD)`, `SD >= max(uG + cG, uD + cD)` (les vitesses de lit sec `uG + 2 cG` et `uD - 2 cD` entrent dans ce cadre).

Dans le cas mixte `SG < 0 < SD`, le flux de masse s'écrit `F = aG hG* - aD hD*` avec

```text
aG = SD (uG - SG) / (SD - SG) >= 0        aD = (-SG) (SD - uD) / (SD - SG) >= 0
```

Si `SG >= 0`, `F = hG* uG` (donc `aG = uG >= 0`, `aD = 0`) ; si `SD <= 0`, `aG = 0`, `aD = -uD >= 0`.

Pour une maille `i` de vitesse `u` selon x, notons `aE` son coefficient de sortie par la face est (elle y est l'état `G`) et `aO` par la face ouest (elle y est l'état `D`), et `lambda` un majorant de `abs(SG)` et `abs(SD)` sur les faces de la maille.

**Énoncé D1a.** `aE <= (lambda + u)/2` et `aO <= (lambda - u)/2`, donc `aE + aO <= lambda`.
Preuve proposée : dans le cas mixte, avec `p = SD` et `m = -SG`, `aE = p (u + m)/(p + m)`. Ses dérivées partielles `m (u + m)/(p + m)²` et `p (p - u)/(p + m)²` sont positives car `-m <= u <= p` : `aE` est croissant en `p` et en `m`, donc majoré par sa valeur en `p = m = lambda`, soit `(lambda + u)/2`. Cas `SG >= 0` : `aE = u <= (lambda + u)/2` car `u <= SD <= lambda`. Cas `SD <= 0` : `aE = 0`, et `(lambda + u)/2 >= 0` car `u >= SG >= -lambda`. Symétrique pour `aO`.

**Énoncé D1b.** `h_i(n+1) >= h_i [1 - dt (aE + aO)/dx - dt (aN + aS)/dy] >= h_i [1 - dt lambda (1/dx + 1/dy)]`. La hauteur reste positive si `dt lambda (1/dx + 1/dy) <= 1`. Pour `dx = dy` : `dt <= dx / (2 lambda)`, soit CFL 1/2. En 1D : CFL 1.
Les contributions des voisines (`+ aD hD*` etc.) sont positives et ne font qu'augmenter `h_i`.

**Énoncé D1c.** La borne est atteinte : une maille au repos entourée de quatre voisines sèches, vitesses d'Einfeldt, perd exactement toute sa masse à CFL 1/2 (`a = c/2` par face). Elle n'est donc pas une marge.

**Énoncé D1d.** `lambda` doit majorer les vitesses d'onde employées par les flux. Si le flux emploie la vitesse de lit sec `uG + 2 cG` et que le pas de temps est calculé avec `max(abs(u) + c)` aux centres, la même maille perd `4 * (2/3) * 0,5 = 4/3` de sa masse à CFL 1/2 : hauteur négative.

Contrôle numérique déjà fait : `../positivite-2d/positivite.py` (400 000 tirages).

## D2. Part de la gravité captée sur une pente uniforme sous-résolue

État uniforme `h`, `u` sur un plan incliné descendant, marche de fond `d = pente * dx` par maille, `r = d/h`. Les états reconstruits sont les mêmes à toutes les faces, donc les flux numériques se compensent d'une face à l'autre et il ne reste dans le bilan de quantité de mouvement d'une maille que les corrections de pression. La force de gravité exacte par maille est `g h d`.

**Énoncé D2a (Audusse et al.).** Force captée `g/2 (h² - (h - d)²) = g h d (1 - r/2)` si `r <= 1`, et `g h²/2 = g h d /(2r)` si `r > 1`.

**Énoncé D2b (Chen et Noelle).** Identique à Audusse si `r <= 1`. Si `r > 1` : `g h²/2 + g h (d - h) = g h d (1 - 1/(2r))`.

**Énoncé D2c.** Avec un frottement de Manning, la vitesse uniforme d'équilibre du schéma vaut donc `sqrt(f)` fois la vitesse normale, `f` étant la part captée. À `r = 0,2` : -5,1 % pour les deux ; à `r = 1` : -29 % pour les deux ; à `r = 10` : -78 % (Audusse), -2,5 % (Chen et Noelle).
Contrôle numérique déjà fait : `../lame-mince/uniforme_frottement.py` (écart à la loi : 4e-13).

**Question ouverte au contradicteur.** Existe-t-il dans la littérature une reconstruction d'ordre 1, équilibrée au repos et positive, qui capte toute la gravité sur une pente uniforme pour `r <= 1` (par exemple la « surface reconstruction method » de Xia et al. 2017, ou un terme source centré) ? Que donne-t-elle dans D2 ?

## D3. Frottement de Manning implicite en solution fermée

Étape de frottement à `h` fixé : `q + a abs(q) q = q°`, `a = dt g n² / h^(7/3)`. Solution : `q = q° * 2 / (1 + sqrt(1 + 4 a abs(q°)))`. Le facteur est dans `]0, 1]` : pas d'inversion, pas d'amplification. En 2D, `abs(q)` est la norme du vecteur débit et le même facteur s'applique aux deux composantes.

## D4. Flux HLLC pour Saint-Venant

Composantes de masse et de quantité de mouvement normale : celles de HLL. Composante tangentielle : `F3 = F1 * vG` si `S* >= 0`, `F1 * vD` sinon, avec
`S* = (SG hD (uD - SD) - SD hG (uG - SG)) / (hD (uD - SD) - hG (uG - SG))`.
Vitesses de lit sec : `SG = uG - cG, SD = uG + 2 cG` si la droite est sèche ; `SG = uD - 2 cD, SD = uD + cD` si la gauche est sèche.
**À confirmer à la source** (Toro 2001 ou un article en accès libre qui reprend la formulation) : la formule de `S*`, le choix du flux tangentiel, les vitesses de lit sec.

## D5. Conditions aux limites par invariants de Riemann (écoulement fluvial normal au bord)

Bord gauche du domaine, maille intérieure `(h_i, u_i)`, vitesse comptée positive vers l'intérieur. L'invariant qui sort du domaine est `u - 2 c`.
- Débit entrant imposé `q_b > 0` : `h_b` est la racine de `q_b / h_b - 2 sqrt(g h_b) = u_i - 2 sqrt(g h_i)`, puis `u_b = q_b / h_b`.
- Niveau imposé `h_b` : `u_b = u_i - 2 sqrt(g h_i) + 2 sqrt(g h_b)`.
Bord droit : même chose avec `u + 2 c`. Validité : régime fluvial au bord (`abs(u) < c`) ; en régime torrentiel entrant, les deux grandeurs sont imposées ; en torrentiel sortant, aucune.
**À vérifier** : existence et unicité de la racine `h_b` (fonction strictement décroissante de `h_b` pour `q_b > 0`), et cohérence des signes.
