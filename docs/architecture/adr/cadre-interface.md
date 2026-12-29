# Choisir le cadre d’interface

Proposition E0 pour le point O4. Relecture attendue, second fournisseur : non disponible.

**Choix proposé.** Partir d’un écran Vue 3 neuf et conserver les cartes, l’horloge et les courbes
dans des modules indépendants du cadre. Réutiliser l’expérience de l’équipe avec Vue.
L’[inventaire](../reuse.md) compte 39 composants liés à Quasar sur 45. Reprendre le front
de GazFlow imposerait de séparer le métier du gaz. Examiner sa fenêtre de bureau à part.

Les [mesures](../../../validation/reports/gates/r0/e0-interface.json) comparent le même écran.
Les douze parcours passent les vérifications fonctionnelles et ne présentent pas de violation
détectée par axe. Le test vise un petit champ synthétique.

| Cadre | Écran en lignes | JS gzip (ko) | Fautes repérées sur 13 | Construction locale médiane (s) |
|---|---:|---:|---:|---:|
| React | 162 | 93,5 | 11 | 1,35 |
| Vue | 175 | 51,3 | 12 | 2,05 |
| Svelte | 151 | 42,8 | 9 | 2,77 |

Sur les trois passes retenues, les mises à jour ciblées coûtent en médiane 1,60 ms par image pour
Vue, 1,69 ms pour React et 1,66 ms pour Svelte sur le fil principal. Les plages se chevauchent.
Le diagnostic HTTP retrouve une icône manquante au premier chargement, sans exception de page.
Le compilateur React porte la charge à 95 ko. Les bibliothèques de carte et de courbes se
construisent séparément. Les essais isolés donnent de 136 à 1 653 ko pour le rendu et de 22 à
175 ko pour les courbes. Le maintien de ces modules hors de la boucle de rendu reste à vérifier.

**Limites.** La machine est partagée. Les coûts de construction ne mesurent pas la CI.
Le contrôle Vue remonte cinq diagnostics, celui de React ignore les sources par défaut dans le
dossier jetable. La copie de GazFlow manque d’une donnée de test. Conserver ces échecs.
Rouvrir si les essais sur le champ réel, l’accessibilité ou le budget du front invalident le choix.
