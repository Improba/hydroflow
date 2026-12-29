# Budgets de CI

**Statut** Acceptée (essai E7, point O6)

**Question.** La CI tient-elle 5 minutes avec les vraies dépendances, sur les machines GitHub d'un dépôt privé ?
**Réponse.** Oui, job par job, pour un espace de travail d'essai, même à cache froid. Le code du projet n'y est pas.

**Montage.** Quatre crates, 253 paquets Rust tiers (axum, tokio, utoipa, schemars, rmcp, zarrs, tiff, rayon, clap), front React, Vite et CesiumJS. Machine `ubuntu-latest` : 2 cœurs, 8 Go. Mesures : [e7-ci.json](../../../validation/reports/gates/r0/e7-ci.json). Sauf mention contraire, les passes sont des relances d'une même exécution, sur un même commit.

| Durée du job en secondes | Froid, toutes les passes | Chaud, toutes les passes |
|---|---|---|
| `rust`, profil sans débogage | 136, 172, 182 | 37, 39, 40 |
| `rust`, profil ordinaire, avec nextest | 164, 167, 220 | 49, 54, 61 |
| `front` | 18, 23, 24 | 19, 21, 23, et 20 dans une autre exécution |

Sous 300 s, la réserve est de 118 s pour `rust` et de 111 s pour le réchauffage (une passe à 189 s, dans une autre exécution ; `rust` y relit ensuite son cache en 37 s). Une passe chacun : dépendance ajoutée, 63 s, le cas le plus léger car `uuid` était déjà verrouillé ; job sans l'archive, 116 s à froid. Le processeur change d'une passe à l'autre ; sur le même modèle, à froid, 182 s sans débogage contre 220 s.

**Choix.**
- À cache chaud : `hygiene` 1 minute (cible de D0 gardée ; 6 à 8 s mesurées sur un contrôle plus simple), `rust` 3 minutes, `front` 2 minutes. L'écart avec la mesure est une réserve choisie.
- À cache froid : `rust` peut dépasser 3 minutes, jamais `timeout-minutes: 5`. `front` n'a pas besoin d'exception. Aucune machine payante.
- Profil `ci` sans débogage : cache de 267 Mo au lieu de 369. rust-lld est déjà le défaut. Pas de nextest : les tests durent 2 s au plus.
- Pas de cache npm au départ, par simplicité : 108 Mo, et des durées voisines à froid et à chaud. Son gain exact n'est pas mesuré.
- Réchauffage : manuel, et sur `main` quand le verrou, un `Cargo.toml`, la chaîne d'outils, la configuration de Cargo ou un workflow de CI change. Plafond de 15 minutes, clé partagée avec `rust`, cache écrit par `main` seulement.
- GitHub efface un cache après [7 jours sans accès](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching). La PR qui suit une pause part donc à froid.

**Non mesuré.** Durée de bout en bout de la CI, attente comprise ; crédit restant et minutes facturées ; code du projet et profil `smoke` ; `hygiene` avec les licences ; dépendance nouvelle au verrou ; `front` sans cache npm ; relecture par une PR du cache de `main` ; absence d'écriture du cache par un job interrompu, qui motive le plafond de 15 minutes ; éditeur de liens (passe perturbée).

**À rouvrir si** `rust` dépasse 2 minutes à chaud ou 4 minutes à froid. Premier levier : sortir l'archive des membres par défaut.

Relecture E7 par Codex GPT-6.2 Sol sur `59ef456`. Accord sur les budgets du canari et le contrôle des PR ouvertes en source et en cible.
