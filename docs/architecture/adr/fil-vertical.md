# Dimensionner le premier exemple avec le fil vertical

**Statut proposé pour R0.** Quel coût retenir pour une onde de rupture sur le relief actuel ?

Le [tableau CPU](../../../validation/reports/gates/r0/fil-vertical.json) décrit le noyau jetable
d’ordre un sur le Reyran. Le scénario libère une retenue fictive dans une gorge initialement sèche.
Le terrain renseigne la surface du lit en eau le jour du vol. Les hauteurs ne reconstituent aucun accident.

La section `sites` reprend le scénario du dossier des sites sur cœur P.
La section `sites_e` décrit une seconde mesure sur cœur E. Le débit porte sur les tuiles
parcourues par un fil en double précision, maxima et temps d’arrivée compris.
Le pic de mémoire couvre le processus entier. L’archive brute contient hauteur et vitesses.
Le débit de grille, lui, compte aussi les tuiles sautées.

Les séries sur cœur P et cœur E restent indicatives sur cette machine partagée.
Le cœur E évite le partage avec un autre fil matériel. Les fenêtres simulées diffèrent,
ce qui interdit d’en déduire un rapport de vitesse entre cœurs.
La fraction active et le pas moyen de l’onde complète changent avec le relief et le régime.
Reprendre ces valeurs sur une autre vallée constitue une hypothèse.

Le contrat doit préciser le coin de grille, le sens des lignes, les valeurs absentes et
les bords par segments. La colonne masquée à l’ouest tient ici lieu de mur.
La sortie libre peut imposer le pas de temps à tout le domaine.

Le recoupement de Xia avec un second noyau scalaire échoue encore au seuil fixé.
Le rapport conserve les écarts de hauteur et de débit ainsi que les échecs antérieurs.
Cette expérience ne valide pas le schéma. Refaire le banc sur machine calme en D1,
avec le moteur, ses sorties et les conditions réelles de chaque site.
