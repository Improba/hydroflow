# Références de validation

Ce dossier porte les références contre lesquelles le moteur est jugé. Elles sont écrites **avant et sans le moteur**, par des agents qui ne l'écrivent pas. Le protocole est dans [docs/science/protocol.md](../../docs/science/protocol.md).

| Dossier | Contenu | Écrit par |
|---|---|---|
| `analytic/` | Un module Python par solution analytique, réécrit d'après les articles, et les fichiers de référence qu'il génère (`analytic/data/`) | Fil validation |
| `residuals/` | Un programme de résidu par solution : il réimplémente la formule d'après l'article, la confronte au module de `analytic/`, l'injecte dans les équations et contrôle le résidu. Chacun a un témoin négatif (formule altérée) qui doit échouer | Contradicteur, autre fournisseur de modèles |
| `oracle/` | Définition de l'image figée du code tiers exécuté, script de lancement, résultats avec empreinte | Fil validation et agent d'exécution |
| `requirements.txt` | Versions épinglées de l'environnement Python isolé (`.work/`) qui exécute ces programmes | Fil validation |

Aucun fichier d'un code tiers n'entre ici. Les formules sont réécrites d'après les articles ; aucun fichier sous licence à copyleft n'est copié.

## Interface d'un module de `analytic/`

Chaque module `analytic/<nom>.py` est autonome (bibliothèque standard, `numpy`, `scipy`), sans effet à l'import, et expose :

| Nom | Rôle |
|---|---|
| `SOURCE` | Clé de [docs/science/bibliography.md](../../docs/science/bibliography.md), section et numéros d'équation de l'article |
| `PARAMS` | Dictionnaire des paramètres physiques et géométriques du cas, en unités SI (dont `g`) |
| `bed(x)` ou `bed(x, y)` | Cote du fond aux points donnés |
| `exact(x, t)` ou `exact(x, y, t)` | Solution exacte **ponctuelle** : `(h, u)` en 1D, `(h, u, v)` en 2D, tableaux `numpy` de la forme des points |
| `cell_average(edges, t)` ou `cell_average(x_edges, y_edges, t)` | Moyennes par maille de `h` et des débits `q = h u` (et `h v`), intégrées exactement ou par quadrature dont l'erreur est contrôlée et inférieure à `1e-12` en relatif |
| `DISCONTINUITIES(t)` | Abscisses des discontinuités de la solution ou de ses dérivées à l'instant `t` (liste vide si la solution est lisse) |

`python -m analytic.<nom> --cells N --time T --out fichier.csv` écrit le fichier de référence : en-tête commenté (`#`) avec la source, les paramètres et la version du module, puis une ligne par maille, en notation à 17 chiffres significatifs. Colonnes en 1D : `x_center,h,q`. En 2D : `x_center,y_center,h,qx,qy`, mailles en ordre lexicographique (y lent, x rapide).

Les grandeurs comparées au moteur sont toujours des **moyennes de maille** : le moteur est un schéma de volumes finis.

## Régénérer les références volumineuses

Pour [les dix périodes de Thacker](../cases/l02-thacker-dix-periodes/case.toml), le cas cite les deux modules et le fichier de dépendances dans ses références. Régénérer les moyennes de maille dans un dossier de travail ignoré par Git. Depuis la racine du dépôt, avec l'environnement de `requirements.txt` activé :

```sh
mkdir -p .work/thacker
PYTHONPATH=validation/references python -m analytic.thacker_planar \
  --cells 200 --time 44.857014654663736 --out .work/thacker/thacker_planar_200_10p.csv
PYTHONPATH=validation/references python -m analytic.thacker_radial \
  --cells 200 --time 22.428507327331868 --out .work/thacker/thacker_radial_200_10p.csv
sha256sum .work/thacker/thacker_*_200_10p.csv
```

Comparer les empreintes aux deux champs de `setup` avant tout rejeu du cas. Conserver cette vérification avec la preuve de porte. Les paramètres numériques de la commande sont ceux du cas.
