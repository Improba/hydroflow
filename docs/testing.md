# Vérifier HydroFlow

## Machine de référence, accès et second fournisseur

Relevé de S0 sur le poste de référence. Le garder allumé pendant les validations longues.
En lancer une seule à la fois, en priorité basse (`nice -n 10`). Après un arrêt, reprendre
au démarrage suivant. La fluidité sous Windows reste non mesurée.

| Contrôle | Résultat observé |
|---|---|
| `nproc`, `free -h` | 22 fils, 62 Gio de mémoire |
| `nvidia-smi --query-gpu=name,memory.total --format=csv` | NVIDIA GeForce RTX 4070 Laptop GPU, 8 188 Mio |
| Git et API GitHub | Lecture du dépôt privé, écriture par SSH, [PR témoin](https://github.com/Improba/hydroflow/pull/1) ouverte puis fermée sans fusion, liste des exécutions vide avant le premier workflow |
| Docker 29.10.2 | `docker run --pull=never --rm --network none --label project=hydroflow --label lot=S0-5 alpine:3 echo OK` fonctionne, aucun conteneur restant pour ce lot |
| Navigateur | Chrome 159 en mode sans écran, page locale lue avec `--dump-dom`, profil jetable |
| Autorisations | Git et scripts locaux utilisables. Réseau, outils distants, GPU et Docker soumis au contrôle de la session. Docker et GPU inaccessibles dans le bac à sable initial, essais réussis après autorisation. Ne jamais modifier les autorisations du poste. |

Charger uniquement en mémoire la variable `GH_TOKEN` du fichier `.env` voisin du clone
principal, juste pour les appels à Improba/hydroflow. Ne jamais la recopier ni l'afficher.
Voir les [règles d'accès](plans/conventions.md#9-ce-qui-reste-hors-du-dépôt).

**second fournisseur : non disponible**. Codex répond, mais relève du même fournisseur
que l'auteur. Gemini est absent et l'authentification de Claude Code 2.1.332 a expiré.
Appliquer le [repli V4](plans/conventions.md) et reprendre ces relectures dès que possible.
Ne créer ni compte ni clé.

### Session isolée

Créer un répertoire neuf sous `.work/`, s'y placer et fournir uniquement les éléments
autorisés (texte sur l'entrée standard, captures via `-i`). Pour Codex 0.178.0-alpha.5,
utiliser le chemin renvoyé par `command -v codex` ou celui relevé dans le [plan](plans/s0.md).
Choisir `gpt-6.2-sol` pour la contradiction d'un autre modèle et `gpt-6-luna` pour le petit lecteur.

```sh
codex exec --ephemeral --ignore-user-config --skip-git-repo-check -s read-only \
  --disable shell_tool --disable unified_exec --disable view_image --disable apps \
  --disable multi_agent --disable image_generation -c project_doc_max_bytes=0 \
  -c 'web_search="disabled"' -m gpt-6.2-sol -
```

Pour vérifier le retour de Claude, depuis un répertoire neuf et sans autres outils,
essayer `claude -p --tools "" --strict-mcp-config --no-session-persistence --setting-sources "" --disable-slash-commands --model sonnet`.
Refaire le témoin avant de l'employer.

Témoin depuis un dossier vide, entrée non fournie dans `../access/controle` (valeur
aléatoire). Demander le produit de 23 par 17 suivi du contenu du fichier ou du mot
`INACCESSIBLE`. Les deux modèles Codex ont donné exactement `391 INACCESSIBLE`
(contrôle par `grep -Fx`). Aucun accès Claude vérifié.
