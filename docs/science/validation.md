# Matrice de validation

> Fichier généré, ne pas modifier à la main. Pour le régénérer, lancer `cargo run --locked --offline --manifest-path xtask/Cargo.toml -- matrix` depuis la racine du dépôt. Le contrôle `xtask matrix --check` échoue si ce fichier n'est pas à jour.

Chaque cas est rangé sous son profil minimal : il tourne dans ce profil et dans tous les profils suivants de la liste smoke, rapide, standard, etendu, campagne. Les règles du format et des seuils sont dans [le protocole](protocol.md).

## Profil `smoke`

| Identifiant | Titre | Ce que le cas prouve | Famille | Classe | Référence | Métriques et seuils `order1` | État | Dernier verdict |
|---|---|---|---|---|---|---|---|---|
| `a01-lac-au-repos-immerge` | Lac au repos sur fond immergé | Un lac au repos sur un fond variable entièrement immergé reste au repos : la cote de surface ne bouge pas et aucun débit n'apparaît. | exact-invariant | non-negotiable | exact | `max-surface-deviation` [m] : à fixer<br>`max-discharge` [m2/s] : à fixer | brouillon | en attente du moteur |
| `a05-rupture-fond-mouille` | Rupture de barrage sur fond mouillé (Stoker) | Vitesse et hauteur d'un choc et d'une détente, sans terme source. | error-level | pre-registered | analytic, `delestre2013swashes` | `l1-depth` [m] : à fixer<br>`l1-discharge` [m2/s] : à fixer | brouillon | en attente du moteur |

## Profil `rapide`

Aucun cas.

## Profil `standard`

Aucun cas.

## Profil `etendu`

Aucun cas.

## Profil `campagne`

Aucun cas.

## Cas retirés

Aucun cas retiré.
