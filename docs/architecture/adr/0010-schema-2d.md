# 0010. Schéma numérique du modèle 2D

**Statut** Proposée pour le point O1 à la porte R0.

## Décision proposée

La [fiche 2D](../../science/models/shallow-water-2d.md) donne les équations et la [bibliographie](../../science/bibliography.md) le statut des sources. Les chemins des mesures partent du [dossier du schéma](../../../validation/reports/gates/r0/schema-2d/LISEZMOI.md).
- Volumes finis d'ordre 1 sur grille cartésienne uniforme, une maille par pixel, `h`, `qx` et `qy` au centre, double précision sur processeur.
- Flux HLLC, avec HLL comme témoin. Vitesses extrêmes des `u ± c` des deux traces, bornées par zéro. Reconstruction de surface de Xia et al. (`xia2017srm`), en différences de cotes.
- Euler explicite puis frottement de Manning implicite en solution fermée (`xia2018friction`). Au seuil sec ou au-dessous, annuler le débit et garder la hauteur. Le défaut de 1e-6 m est une convention à étudier en D1.
- Calculer `dt = C / (ax/dx + ay/dy)` sur l'état courant, avec `ax` et `ay` maxima de `abs(u) + c` et `abs(v) + c` sur tous les centres et toutes les traces de bord. Retenir `0 < C < 1`, par défaut 0,9. Contrôler le budget sortant. Toute hauteur négative arrête le calcul.
- Mur par miroir. Aux bords ouverts, flux physique et correction de pente de la fiche, section 6. Un invariant sortant ne sert qu'au niveau ou au débit fluvial avec deux états actifs fluviaux. Sinon, copie en sortie libre ou trace complète à une entrée torrentielle déclarée. Rejeter une condition imposée incompatible avant le pas.

## Motifs et essais

- Sur un plan à hauteur uniforme active, les reconstructions d'Audusse et de Chen et Noelle ne captent que `1 - r/2` de la pente pour `r <= 1` (marche absolue sur hauteur). Au-delà les fractions sont `1/(2r)` et `1 - 1/(2r)` (`chen2017reconstruction`, `essais-du-fil-science/uniforme_frottement.txt`). La reconstruction retenue garde la force entière. Voir les huit rapports et la convergence sur lame mince dans `depart-reconstruction/DEPARTAGE.md`, T2 et T3, et `essais-du-fil-science/recoupement.txt`.
- La borne `C = 1` en nombres réels est atteinte au front sec. Le raisonnement HLL intérieur de `relecture-equations/RELECTURE.md`, D1, est contrôlé sur 60 000 configurations par mode dans `relecture-equations/resultats.txt`. Les 400 000 croix et l'optimisation distincte viennent de `relecture-fiches/resultats.txt`. Les négatifs d'arrondi à la limite motivent la marge (`relecture-fiches/resultats-2.txt`).
- Les ondes de lit sec à `2c` invalident ce pas aux centres (D1d). T10 compare les erreurs de hauteur sur quatre ruptures à 6 s avec HLL. Le gain sur ces essais ne prouve pas la justesse du futur moteur.
- Un fantôme HLLC ne garantit pas le débit imposé. Un flux physique sans contrôle intérieur peut vider la maille, et sans source de pente il rompt l'équilibre uniforme. La section 5.6 de la fiche démontre la borne des sorties pour les seules branches admises. Témoins dans `relecture-fiches/resultats-2.txt` et `bords-et-positivite/results.json`.
- Le prétraitement lit jusqu'à quatre centres par face et prolonge le fond de façon affine aux extrémités. L'évolution utilise la maille et ses voisines directes. La racine de débit se résout au bord. Le portage sur carte graphique et la simple précision restent à mesurer (O9).

## Alternatives et réserves

Conserver Audusse comme témoin. Écarter ici Roe augmenté (preuve supplémentaire), l'inertie locale (elle ne restitue pas les relations de saut du système complet) et l'implicite global. Reporter l'ordre 2 à l'essai erreur contre coût de D1 (O8) et suivre V14 pour le maillage.
En D1, éprouver les régimes de bord, la stabilité, la positivité et les symétries. Voir les [limites](../../science/limits.md), dont le débit sur relief sous-résolu (T6) et les oscillations de Thacker (T8, comparaison de la variation totale et de l'erreur L1 de hauteur à Audusse avec ondes (b) et seuil de Lu).

Accord du contradicteur : refusé lors des deux relectures (Codex, GPT-6, 29 décembre 2026). [Dernier refus](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) repris par Codex. Pour cette reprise, second fournisseur : non disponible (V4). Nouvel accord indépendant en attente.
