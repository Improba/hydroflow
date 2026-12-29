# Chaîne de contrats

**Statut** Proposée, à relire par le contradicteur, second fournisseur : non disponible. **Essai** E4 (O5). **Mesures** `validation/reports/gates/r0/e4-contrats.json`.

**Question.** Une seule définition Rust peut-elle produire le schéma d'étude, la description OpenAPI, les types TypeScript et les outils MCP, sans divergence ? **Réponse : oui pour la forme et les bornes d'un champ**, si chaque contrainte vit dans un type. Les règles entre champs restent du code.

**Candidats** (une section d’étude, 27 chemins comparés, 41 documents passés par chaque porte)
| Chaîne | Écarts entre sorties | Documents divergents | Dépendances |
|---|---|---|---|
| A. schemars, types bornés, registre d'opérations maison, openapi-typescript | 0 | 2 | 80 |
| B. Types nus, utoipa et schemars | OpenAPI 7, TypeScript 3 (11 avec ts-rs) | 16 | 89 |
| C. Types de A, aide pour OpenAPI | 0 | 2 | 87 |

**Choix : A.** Un registre déclare chaque opération une fois ; il en tire la route HTTP, la description OpenAPI 3.1 et l'outil MCP (263 lignes d'essai). schemars est déjà exigé par le SDK MCP. En B, les bornes sont recopiées, et serde accepte ce que le schéma refuse. En C, seule une préversion d'aide lit schemars 1. Elle est le repli si le registre grossit.

1. Borne, unité, longueur ou motif : dans un type qui refuse à la lecture et écrit son schéma. Jamais d'attribut de borne sur un type nu. Un motif a aussi une longueur maximale.
2. `deny_unknown_fields` partout ; variante sans champ écrite `Wall {}`, car `Wall` laisse passer un champ inconnu.
3. Entier plafonné à 2^53 - 1 ; au-delà, texte hexadécimal de longueur fixe. Absent et nul se distinguent par une double option.
4. `serde_json` avec `float_roundtrip` : sans elle, 7,9 % des réels tirés changent en étant écrits puis relus, ce qui casserait le rejeu.
5. `openapi-typescript` avec `--default-non-nullable=false` ; types d'entrée et de sortie séparés.
6. En CI : régénérer et comparer aux fichiers versionnés (environ 1,1 s hors compilation), puis passer le lot de documents par toutes les portes (3,7 s).

**MCP.** Viser la révision testée 2026-07-28, sans état, avec rmcp 3.17.1 épinglé, **et garder les révisions antérieures que le SDK sait servir** : avec la seule révision 2026-07-28, le client TypeScript officiel est refusé en version 1.32.3, et en 2.6.0 dans son réglage par défaut. Un calcul long rend aussitôt un `run_id`, ensuite interrogé. L’extension Tasks reste hors essai.

**À vérifier par du code.** Règles entre champs (`verifier`) ; accord entre le contrôle et le schéma de chaque nouveau type borné, par des documents aux limites, car la comparaison des sorties ne voit pas cette faute. Deux écarts connus : `42.0` pour un entier est accepté par le schéma et Ajv, refusé par Serde, HTTP et MCP ; une clé en double est refusée en HTTP et admise en MCP.

**Non mesuré.** Durée de compilation sur machine libre : les trois passes ont été perturbées (A à froid : 51 à 107 s), elles ne départagent pas les chaînes. E7 ne mesure qu’une seule configuration. Taille des binaires non comparable. Routes binaires et événements, clients MCP d'agents réels, typeshare et specta.

**Rouvrir si** le registre dépasse 500 lignes, si aide publie une version stable sur schemars 1, ou si le SDK MCP change de générateur de schémas.
