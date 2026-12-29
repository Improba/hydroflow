# Parcours de référence

> État au 29 décembre 2026. Six parcours, un par persona de [personas.md](personas.md), pour guider la structure des écrans, les maquettes et les missions d'usage. Rien n'est encore développé.
> Ce document ne crée aucune fonctionnalité. Chaque étape cite les lignes de [PRODUCT.md](../PRODUCT.md) qu'elle sert ; en cas d'écart, PRODUCT.md fait foi et ce document est corrigé.
> Les principes qui règlent ce que les écrans montrent sont dans [principles.md](principles.md).

## Comment lire ce document

**Statuts.** Une ligne citée sans mention est `prévu` : elle est dans le périmètre engagé jusqu'à D2. Une ligne `à l'étude` est toujours suivie de la mention « (à l'étude) ». L'étape qui la traverse dit ce que l'on fait sans elle, et ce qui manque. Chaque parcours reste faisable avec les seules lignes `prévu`.

**Écrans.** Les numéros sont ceux de [r0-produit.md](../plans/r0-produit.md), section 3 : 1 accueil et exemples ; 2 import du terrain et provenance ; 3 contrôle avant calcul ; 4 cible et file des calculs ; 5 résultats ; 6 comparaison ; 7 qualité et limites ; 8 scène 3D locale ; 9 mode 2D léger. « Studio » désigne la structure commune (F-STU-002) : arbre de l'étude, panneau des propriétés et des diagnostics. « CLI » et « client MCP » désignent une étape hors de l'interface.

**Renvois.** Une page de maquette cite un parcours par son numéro et son étape, par exemple « P1, étape 5 ».

**Moments de vérité.** Ce sont les étapes où le persona décide de faire confiance ou de s'arrêter. Ils reprennent la ligne « Ce qui le ferait s'arrêter » de sa fiche.

| Parcours | Persona | En une phrase |
|---|---|---|
| P1 | Lucie | Le parcours de dix minutes : ouvrir un exemple, lancer un calcul, lire une courbe, comparer deux variantes. C'est l'étalon (PRODUCT.md, section 1.3) |
| P2 | Karim | Une étude sur un terrain réel, de la zone tracée au premier résultat |
| P3 | Hélène | Juger un résultat par ses preuves et ses limites avant de s'y fier |
| P4 | Nadia | Lire une étude sans la lancer, pour signer |
| P5 | Mathieu | Rejouer en ligne de commande une étude préparée dans l'interface |
| P6 | Thomas | Confier l'étude à un agent, voir son plan avant le calcul, retrouver ce qu'il a fait |

## P1. Lucie : le parcours de dix minutes

| | |
|---|---|
| Sa question | « Sur un cas tout prêt, est-ce que j'arrive à lancer un calcul, à lire une courbe, et à dire ce qui change vraiment entre deux variantes ? » |
| Point de départ | Le studio ouvert dans son navigateur, servi par sa machine (F-DIS-001). Aucune étude ouverte, aucun manuel lu |
| Critère de réussite | Deux calculs terminés dans la liste des calculs. Lucie lit une valeur sur la courbe d'une sonde, nomme la seule hypothèse qui diffère entre les deux variantes et le sens de l'écart à cette sonde, et ses réponses égalent les données de la comparaison. Le tout dans la cible de la section 1.3 de PRODUCT.md |

| N° | Ce qu'elle veut faire | Ce qu'elle voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Partir d'un cas tout prêt | Trois entrées : ouvrir une étude, choisir un exemple, créer une étude. Chaque exemple dit en une ligne ce qu'il calcule et s'il demande un service en ligne. L'exemple synthétique n'en demande aucun | 1 | F-STU-001, F-PRJ-003 |
| 2 | Comprendre ce qui est réglé | L'arbre de l'étude, la carte du terrain, les propriétés. Chaque valeur dit si elle est un choix de l'étude ou une valeur par défaut, avec sa justification. Les réglages avancés sont repliés, et le panneau dit qu'ils existent | Studio | F-STU-002, F-STU-003, F-2D-002, F-2D-003 |
| 3 | Savoir si l'étude est prête | La liste des contrôles, tous passés, puis l'estimation : mailles, pas de temps, durée, mémoire, taille des résultats | 3 | F-PRJ-002, F-EXE-005 |
| 4 | Lancer et suivre | Le calcul passe de « en attente » à « en cours ». La progression suit le temps simulé atteint, pas une barre décorative. Les ressources utilisées et les avertissements s'affichent au fil du calcul | 4 | F-EXE-001, F-EXE-002, F-EXE-004 |
| 5 | Lire la carte et une courbe | La carte de hauteur d'eau, avec unité, légende et palette lisible par tous. Le curseur de temps. Un clic sur une sonde ouvre sa courbe de hauteur, synchronisée avec le curseur. Entre deux instants enregistrés, la mention « affichage interpolé » apparaît. Le résumé des diagnostics et l'état du calcul restent visibles | 5 | F-STU-004, F-STU-005, F-STU-006, F-QUA-003, F-QUA-007 |
| 6 | Faire une variante | « Dupliquer en variante » crée une copie nommée. Elle change une valeur ; le panneau marque la valeur modifiée par rapport à l'étude d'origine, qui reste intacte. Elle repasse par les étapes 3 et 4 | Studio, 3 | F-PRJ-009, F-STU-003 |
| 7 | Comparer | Les deux variantes côte à côte ou superposées, sur un temps commun. La carte d'écart et la courbe d'écart à la sonde. Le tableau des hypothèses qui diffèrent : une seule ligne, la valeur qu'elle a changée | 6 | F-CMP-002 |
| 8 | Garder la courbe pour le rapport | Export de la série de la sonde en tableau | 6 | F-CMP-003 |

**Moments de vérité.**
- Étape 3 : si un contrôle échoue, le message dit quel champ corriger et pourquoi. Un message qui ne le dit pas l'arrête.
- Étapes 2 et 6 : aucun réglage dont dépend le résultat n'est caché. Replié, oui ; invisible, non.
- Étape 7 : le tableau des hypothèses qui diffèrent lui permet de dire que l'écart vient de sa modification et non d'un réglage du calcul. C'est la réponse à sa question.

**États anormaux.**

| Situation | Ce que l'écran doit dire |
|---|---|
| Étude invalide après sa modification (étape 6) | L'écran 3 liste le contrôle en échec, le champ, la valeur attendue et son unité. Le lancement est indisponible, et le bouton dit pourquoi |
| Calcul annulé ou interrompu | L'état « annulé » ou « interrompu » s'affiche dans la liste. Le résultat est marqué partiel jusqu'au dernier instant enregistré. Dans la comparaison, la variante partielle porte cette marque et rien n'est montré au-delà de son dernier instant |
| Fond de carte coupé | Le studio reste utilisable. Un bandeau dit que le fond de carte est coupé ; le terrain et les résultats s'affichent sans lui (F-STU-010, F-DIS-002) |

Aucune ligne `à l'étude` n'est traversée.

## P2. Karim : une étude sur un terrain réel

| | |
|---|---|
| Sa question | « Où va l'eau, à quelle hauteur et en combien de temps, pour cette crue, sur mon secteur ? » |
| Point de départ | L'accueil. Il a l'hydrogramme de la crue dans un fichier, et parfois son propre fichier d'altitudes |
| Critère de réussite | Un calcul terminé sur sa zone. Karim lit la hauteur maximale à une sonde et l'hydrogramme à une section, l'hypothèse de fond du lit est visible sur les résultats, et ses exports se relisent dans un autre outil. Pour aller jusqu'à la comparaison, il enchaîne les étapes 6 et 7 de P1 ; la cible du tout est l'objectif CAP-3 de PRODUCT.md |

| N° | Ce qu'il veut faire | Ce qu'il voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Créer une étude et tracer la zone | « Créer une étude », puis la carte avec un fond de carte. Il trace l'emprise de calcul. Il peut aussi la saisir dans le fichier d'étude | 1, 2 | F-STU-001, F-STU-010, F-PRJ-008 |
| 2 | Obtenir le relief | Deux voies : la source publique de relief, ou l'import de son fichier avec son système de coordonnées et sa référence d'altitude. Avant tout appel, l'écran dit que l'emprise sera envoyée au service public et demande son accord. Le relief récupéré va dans le cache local | 2 | F-PRJ-005, F-PRJ-004, F-DIS-002 |
| 3 | Savoir ce que vaut ce relief | Source, licence, date, empreinte, transformations. Les lacunes et les zones sans valeur sont dessinées sur la carte, avec ce que le calcul en fait. Rien n'est comblé en silence | 2 | F-PRJ-007 |
| 4 | Traiter le fond du lit | L'écran dit que le relief ne voit pas sous l'eau. Il fournit une bathymétrie, ou déclare une hypothèse de fond. Rien n'est proposé à sa place. L'hypothèse reste signalée sur la carte et dans tous les résultats | 2 | F-PRJ-006 |
| 5 | Placer sondes et sections | Il pose les sondes et les sections sur la carte, et les nomme | 2 | F-PRJ-008 |
| 6 | Fixer conditions et frottement | Hydrogramme d'entrée, condition à l'aval, état de départ. Frottement par zone : la valeur par défaut est affichée avec sa source, et il la remplace | Studio | F-2D-002, F-2D-003, F-STU-003 |
| 7 | Contrôler et estimer | Les contrôles, puis l'estimation. Il fixe le nombre de cœurs et la durée maximale | 3 | F-PRJ-002, F-EXE-005, F-EXE-004 |
| 8 | Lancer et suivre | La file montre son calcul, son état, sa progression réelle, ses avertissements | 4 | F-EXE-001, F-EXE-002 |
| 9 | Lire ses repères | Carte de hauteur et de vitesse, carte des maxima, curseur de temps, courbes aux sondes, débit à la section, coupe et profil en long | 5 | F-STU-004, F-STU-005, F-STU-006, F-STU-007, F-STU-009 |
| 10 | Exporter vers ses outils | Séries en tableau, champs calculés dans un format ouvert | 5 | F-CMP-003, F-CMP-004 |

**Moments de vérité.**
- Étape 4 : un fond de rivière inventé sans le dire l'arrête. L'hypothèse doit être la sienne, et rester visible.
- Étape 6 : s'il ne peut pas fixer lui-même le frottement ou les conditions aux bords, il s'arrête.
- Étape 7 : l'estimation avant le lancement lui dit si l'étude tient dans son budget d'heures.
- Étape 10 : un export qu'il ne relit pas ailleurs l'arrête.

**États anormaux.**

| Situation | Ce que l'écran doit dire |
|---|---|
| Fond de carte coupé (étape 1) | Le bandeau le dit. Le tracé reste possible sur le relief seul, ou par saisie dans le fichier d'étude |
| Service de relief injoignable (étape 2) | Si l'emprise est dans le cache, l'écran le dit et s'en sert. Sinon, il dit que le relief n'a pas pu être récupéré et propose l'import d'un fichier |
| Étude invalide (étape 7) | Chaque contrôle en échec renvoie au champ fautif : condition à l'aval absente, unité incohérente, sonde hors de l'emprise |
| Calcul échoué ou interrompu | L'état est affiché avec sa cause. Le résultat existant est marqué partiel. La reprise depuis le dernier point de reprise existe hors du studio (F-EXE-003, CLI, API et MCP) ; l'écran le dit |
| Résultat non convergé | Carte et courbes portent la marque « non convergé » et les diagnostics s'ouvrent ; le rendu n'est jamais celui d'un résultat valide (F-QUA-006) |

**Lignes `à l'étude` traversées.** Chercher un lieu par son nom (F-STU-012, à l'étude) : sans elle, il se repère sur le fond de carte ou saisit l'emprise. L'effet d'une digue ou d'un remblai (F-PRJ-013, à l'étude) et les ouvrages représentés par des lois (F-2D-005, à l'étude) ne sont pas faisables en D2 : le parcours s'arrête à l'écoulement sur le terrain tel qu'il est. Confronter le calcul à des mesures de station (F-PRJ-011, F-CMP-007, à l'étude) manque aussi. La carte de l'instant d'arrivée de l'eau et de la durée de submersion (F-STU-013, à l'étude) répondrait à « en combien de temps » : sans elle, il lit l'arrivée sur les courbes des sondes. Reprendre un calcul interrompu depuis le studio (F-EXE-013, à l'étude) : sans elle, la reprise passe par la CLI.

## P3. Hélène : juger un résultat par ses preuves

| | |
|---|---|
| Sa question | « Ce modèle sait-il traiter cet écoulement ? Qu'est-ce qui prouve ce chiffre, et où s'arrête ce qu'il dit ? » |
| Point de départ | Une étude d'onde de rupture à l'aval d'un ouvrage, déjà calculée par un collègue ou fournie en exemple |
| Critère de réussite | Pour une valeur lue à une sonde, Hélène cite le domaine de validité du modèle, au moins un cas de validation qui couvre ce régime, les échecs conservés de la matrice, et les zones de la carte hors du domaine. Elle dit ce que le modèle ne calcule pas pour son ouvrage |

| N° | Ce qu'elle veut faire | Ce qu'elle voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Ouvrir le résultat | L'étude et son calcul. L'état du calcul vient en premier, avant la carte | 1, 5 | F-STU-001, F-EXE-002 |
| 2 | Voir les limites sur la carte | Les zones hors du domaine de validité sont hachurées sur le résultat. Une légende distingue ce qui est mesuré, calculé et supposé | 5, 7 | F-QUA-007, F-STU-004 |
| 3 | Lire la fiche du modèle | À un clic du résultat : équations, hypothèses, domaine de validité, limites connues | 7 | F-QUA-004 |
| 4 | Lire la matrice de validation | Quel cas prouve quoi, réussi ou non, échecs conservés, moyens de vérification employés | 7 | F-QUA-005 |
| 5 | Lire les diagnostics du calcul | Bilan de volume, hauteurs restées positives, pas de temps, avertissements expliqués, dont ceux qui signalent des mailles hors du domaine | 7 | F-QUA-003 |
| 6 | Remonter à l'origine d'un chiffre | Depuis la valeur : la provenance des données et la nature de chaque entrée, mesurée, calculée ou supposée. Le dossier complet du calcul (version du moteur, empreintes, options) se lit par la CLI ; le lire dans le studio est une ligne à l'étude | 5, 2, CLI | F-PRJ-007, F-QUA-007, F-QUA-001 ; F-QUA-009 (à l'étude) |
| 7 | Regarder l'écoulement près de l'ouvrage | La coupe et le profil en long. La fiche du modèle dit ce que le calcul 2D ne dit pas : efforts sur l'ouvrage, forme du jet | 5, 7 | F-STU-007, F-QUA-004 |

**Moments de vérité.**
- Étape 2 : elle juge le résultat seulement si ses limites sont à côté de lui. Un rendu flatteur sans diagnostic l'arrête.
- Étape 7 : un outil qui présente un calcul 2D comme une étude d'ouvrage l'arrête. L'écran dit ce que le modèle ne sait pas faire.
- Partout : aucune physique ne s'active en silence (F-1D-005 est `écarté`).

**États anormaux.**

| Situation | Ce que l'écran doit dire |
|---|---|
| Résultat non convergé | Un bandeau « non convergé » au-dessus de la carte, un rendu distinct de celui d'un résultat valide, les diagnostics ouverts sur le critère en cause |
| Résultat partiel | La marque « partiel », le dernier instant enregistré, la cause de l'arrêt |
| Échecs dans la matrice | Montrés au même rang que les réussites, jamais repliés ni filtrés par défaut |

**Lignes `à l'étude` traversées.** La vue en relief (F-STU-008, à l'étude) porterait la mention « vue en relief d'un calcul 2D » ; sans elle, la carte plane et la coupe donnent la même information. La scène 3D locale (F-LOC-002, à l'étude, D4a) et le calcul 3D d'un cas borné (F-LOC-004, à l'étude) répondraient à ses questions sur l'ouvrage : en D2, le parcours s'arrête à ce que dit la fiche du modèle.

## P4. Nadia : lire une étude pour la signer

| | |
|---|---|
| Sa question | « Puis-je m'appuyer sur ce résultat, et que dois-je dire de ses limites devant le client ? » |
| Point de départ | L'étude de Lucie, avec ses deux variantes calculées, ouverte dans le studio sur le poste où elle se trouve. Nadia ne lance aucun calcul |
| Critère de réussite | Sans lancer de calcul (la liste des calculs n'a pas changé), Nadia nomme les hypothèses qu'elle doit assumer, les zones hors du domaine de validité, l'état de chaque calcul, et l'hypothèse qui distingue les deux variantes |

| N° | Ce qu'elle veut faire | Ce qu'elle voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Ouvrir l'étude | L'arbre de l'étude, la liste des calculs et l'état de chacun | 1, 4 | F-STU-001, F-EXE-001, F-EXE-002 |
| 2 | Savoir avec quelles données | La provenance de chaque donnée ; ce qui est supposé (fond du lit, hydrogramme, frottement par défaut) est marqué comme tel | 2 | F-PRJ-007, F-PRJ-006, F-QUA-007 |
| 3 | Voir les choix faits | Les valeurs par défaut gardées et celles modifiées, chacune avec sa justification | Studio | F-STU-003 |
| 4 | Savoir ce qui est validé | Domaine de validité, zones hors domaine, état de la matrice, fiche du modèle | 7 | F-QUA-007, F-QUA-005, F-QUA-004 |
| 5 | Lire les avertissements | Diagnostics et avertissements de chaque calcul, en mots du métier ; un résultat partiel ou non convergé est marqué partout | 7 | F-QUA-003, F-QUA-006 |
| 6 | Comparer les variantes | Côte à côte, avec le tableau des hypothèses qui diffèrent | 6 | F-CMP-002 |
| 7 | Chiffrer une variante de plus | Sur une copie de l'étude, l'estimation de durée et de ressources, sans rien lancer ni toucher à l'origine | 3 | F-PRJ-009, F-EXE-005 |

**Moments de vérité.**
- Étapes 1 et 5 : un outil qui ne distingue pas un résultat partiel d'un résultat valide l'arrête.
- Partout : un jargon qu'elle doit faire traduire l'arrête. Les libellés sont ceux de l'hydraulicien.
- Étape 4 : elle signe seulement si ce qui est validé et ce qui ne l'est pas se lit sans ouvrir le modèle.

**États anormaux.**

| Situation | Ce que l'écran doit dire |
|---|---|
| Une variante non convergée ou partielle | La liste et la comparaison portent la marque ; les écarts calculés avec elle portent la même marque |
| Poste modeste | La carte plane reste lisible ; voir la vue légère ci-dessous |

**Lignes `à l'étude` traversées.** La synthèse d'étude reproductible (F-CMP-006, à l'étude) est ce qu'elle voudrait signer. Sans elle, elle assemble sa lecture à partir des écrans 2, 6 et 7 et des tableaux exportés (F-CMP-003) ; il manque un document dont chaque chiffre renvoie à son dossier de calcul. Recevoir l'étude avec ses résultats, pour la lire sur son propre poste sans rien recalculer (F-CMP-009, à l'étude) : sans elle, elle lit l'étude sur le poste où elle a été calculée. La vue plane légère (F-STU-008, à l'étude) : sans elle, la carte de l'écran 5 est déjà une vue plane. Le coût d'une variante de plus n'est donné qu'en durée et en ressources ; le temps et le coût par calcul relèvent des campagnes (F-EXE-006, à l'étude).

## P5. Mathieu : rejouer en ligne de commande

| | |
|---|---|
| Sa question | « Si je rejoue cette étude en ligne de commande, sur une autre machine, est-ce que je retrouve exactement les mêmes champs ? Et quel cas de validation couvre cet usage ? » |
| Point de départ | Une étude préparée et calculée dans le studio par Karim. Mathieu travaille dans un terminal |
| Critère de réussite | Les empreintes des champs de son calcul égalent celles du calcul fait dans le studio. Il cite les cas de la matrice qui couvrent le régime de l'étude, avec leur résultat |

| N° | Ce qu'il veut faire | Ce qu'il voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Récupérer l'étude | Karim exporte l'étude complète : fichier d'étude, références des données, manifeste | 5 | F-CMP-005 |
| 2 | Lire le fichier d'étude | Un seul fichier lisible, le même pour toutes les surfaces | CLI | F-PRJ-001 |
| 3 | Valider | La commande de validation rend un résultat lisible par un programme et un code de sortie documenté, sans poser de question | CLI | F-PRJ-002, F-CLI-001, F-CLI-002 |
| 4 | Estimer et lancer | L'estimation, puis le calcul avec ses ressources fixées | CLI | F-EXE-005, F-EXE-004, F-EXE-001 |
| 5 | Comparer les empreintes | Le dossier de son calcul et celui du studio portent les mêmes empreintes de champs. Par l'API, même résultat | CLI | F-CLI-003, F-QUA-002, F-QUA-001, F-API-001 |
| 6 | Lire la matrice et la fiche | Cas, résultats, échecs conservés, moyens de vérification ; domaine de validité du modèle | CLI, 7 | F-QUA-005, F-QUA-004 |

**Moments de vérité.**
- Étape 5 : un écart inexpliqué entre deux exécutions l'arrête. Les deux dossiers de calcul portent tout ce qui permet de l'expliquer : étude exacte, version du moteur, empreintes des données, options, ressources.
- Étape 6 : un seuil de validation déplacé l'arrête ; les échecs restent dans la matrice.
- Partout : une performance annoncée sans mesure l'arrête. Aucun écran ni aucune sortie n'affiche de durée qui ne soit pas mesurée ou présentée comme une estimation.

**États anormaux.**

| Situation | Ce que la CLI doit dire |
|---|---|
| Étude invalide | Code de sortie d'échec, et le message dit quel champ corriger |
| Donnée absente sur la nouvelle machine | La donnée manquante est nommée par sa référence et son empreinte ; aucune question n'est posée |
| Calcul interrompu | État « interrompu » ; la reprise depuis le dernier point de reprise donne les mêmes champs qu'un calcul d'une traite (F-EXE-003) |

**Lignes `à l'étude` traversées.** Rejouer soi-même toute la validation en une commande (F-QUA-008, à l'étude) : sans elle, il lit la matrice et le rapport produits par le projet, sans pouvoir les refaire sur sa machine. Une campagne de calculs (F-EXE-006, à l'étude) dépasse ce parcours.

## P6. Thomas : confier l'étude à un agent

| | |
|---|---|
| Sa question | « L'agent peut-il préparer et lancer la variante sans que je perde la main, et puis-je retrouver ensuite ce qu'il a fait ? » |
| Point de départ | Une étude existante. Son client MCP est relié au serveur MCP local. Il demande à l'agent de préparer une variante qui change une hypothèse, de la calculer et de la comparer |
| Critère de réussite | Les hypothèses modifiées sont celles du plan qu'il a accepté, et celles que le studio affiche dans le tableau des hypothèses qui diffèrent. Un seul calcul par variante. Chaque chiffre rapporté par l'agent se retrouve dans un dossier de calcul |

| N° | Ce qu'il veut faire | Ce qu'il voit, ce que l'outil lui dit | Écran | Lignes |
|---|---|---|---|---|
| 1 | Laisser l'agent s'informer | L'agent obtient les modèles disponibles, leurs limites et les cas de référence | Client MCP | F-MCP-001, F-MCP-003 |
| 2 | Voir le plan avant d'agir | Avant la copie de l'étude et avant le calcul : le plan d'exécution, les ressources demandées, l'estimation, les hypothèses modifiées. Thomas accepte ou refuse | Client MCP | F-MCP-005, F-PRJ-009, F-EXE-005 |
| 3 | Lancer sans bloquer | Un identifiant rendu aussitôt, un état que l'on interroge, aucun calcul lancé deux fois | Client MCP | F-MCP-002, F-EXE-002 |
| 4 | Recevoir des résultats lisibles | Des résumés, des séries de sondes et des références vers les fichiers, jamais un champ entier | Client MCP | F-MCP-004, F-QUA-001 |
| 5 | Comparer | Écarts chiffrés entre les deux calculs | Client MCP | F-CMP-001 |
| 6 | Reprendre la main dans le studio | L'étude préparée par l'agent s'ouvre comme n'importe quelle autre. La comparaison montre exactement ce qui a changé | 1, 6 | F-STU-001, F-CMP-002 |
| 7 | Rejouer ce qu'il a fait | La même étude, rejouée en ligne de commande, donne les mêmes empreintes | CLI | F-CLI-003, F-QUA-002 |

**Moments de vérité.**
- Étape 2 : un agent qui modifie une hypothèse sans le signaler l'arrête. Le plan les nomme avant, le tableau du studio les montre après.
- Étape 3 : un calcul lancé deux fois l'arrête.
- Étape 4 : un chiffre dont on ne sait pas s'il vient du calcul l'arrête. Chaque valeur rendue porte la référence de son dossier de calcul ; aucune n'est produite par l'agent (constante 2).

**États anormaux.**

| Situation | Ce que l'outil doit dire |
|---|---|
| Plan refusé | Rien n'est copié, rien n'est lancé, et la réponse le confirme |
| Étude invalide | Les messages de contrôle, champ par champ ; aucun calcul n'est lancé |
| Calcul interrompu | État « interrompu », résultat marqué partiel ; la reprise est offerte par le MCP (F-EXE-003) |

**Lignes `à l'étude` traversées.** Le journal de ce que l'agent a fait (F-MCP-007, à l'étude) est ce qu'il attend du studio. Sans lui, il retrouve le travail de l'agent par les variantes créées, les dossiers de calcul et le tableau des hypothèses qui diffèrent ; il manque la trace des actions qui ne laissent ni variante ni calcul. Une campagne de nombreuses variantes (F-EXE-006, à l'étude) dépasse ce parcours.

## Écrans et parcours

| Écran | Persona servi en premier | Doivent s'y retrouver | Parcours | Lignes |
|---|---|---|---|---|
| 1. Accueil et exemples | Lucie | Karim, Hélène, Nadia, Thomas | P1 à P4, P6 | F-STU-001, F-PRJ-003, F-DIS-001 |
| 2. Import du terrain et provenance | Karim | Nadia, Hélène | P2, P3, P4 | F-PRJ-004 à F-PRJ-008, F-STU-010, F-DIS-002 |
| 3. Contrôle avant calcul | Lucie | Karim, Nadia | P1, P2, P4 | F-PRJ-002, F-EXE-005, F-STU-003 |
| 4. Cible et file des calculs | Karim | Mathieu, Lucie, Nadia | P1, P2, P4 | F-EXE-001, F-EXE-002, F-EXE-004 ; F-EXE-008 (à l'étude) |
| 5. Résultats | Karim | Lucie, Hélène, Nadia | P1, P2, P3, P5 | F-STU-004 à F-STU-007, F-STU-009, F-CMP-003 à F-CMP-005, F-QUA-006 |
| 6. Comparaison | Lucie | Nadia, Thomas, Karim | P1, P4, P6 | F-CMP-002, F-PRJ-009, F-CMP-003 |
| 7. Qualité et limites | Hélène | Nadia, Mathieu, Lucie | P3, P4, P5 | F-QUA-003 à F-QUA-007 |
| 8. Scène 3D locale | Hélène | aucun autre en D2 | P3 (à l'étude) | F-LOC-002 (à l'étude) |
| 9. Mode 2D léger | Nadia | Lucie, Karim | P4 (à l'étude) | F-STU-008 (à l'étude) |

Les écrans 4, 8 et 9 touchent des lignes `à l'étude` : ils sont maquettés pour instruire, pas pour engager (r0-produit.md, section 3). Sur l'écran 4, seule la file des calculs est `prévu` ; le choix de la cible ne l'est pas.

**États à dessiner.** « Hors ligne » veut dire : un service externe est coupé (fond de carte, relief public). Le studio, lui, est servi par la machine.

| Écran | Vide | Chargement | Partiel | Échec | Non convergé | Hors ligne |
|---|---|---|---|---|---|---|
| 1 | Aucune étude : les trois entrées et les exemples, rien d'autre | La liste des études se remplit, les entrées restent utilisables | Une étude dont un calcul est partiel porte la marque dans la liste | Une étude illisible est nommée, avec la raison et le fichier en cause | Une étude dont un calcul est non convergé porte la marque dans la liste | Les exemples qui demandent un service en ligne le disent ; l'exemple synthétique reste ouvert |
| 2 | Aucun terrain : les deux voies, source publique ou fichier | Récupération ou lecture en cours, avec ce qui est déjà reçu | Relief incomplet : les zones manquantes sont dessinées et comptées | Fichier refusé ou service en erreur : la cause et ce qu'on peut faire | Sans objet : aucun calcul sur cet écran | Fond de carte coupé ; relief pris du cache s'il existe, sinon proposition d'importer un fichier |
| 3 | Rien à contrôler tant qu'il manque le terrain ; l'écran dit quoi fournir | Contrôles en cours, un par un | Une partie des contrôles a pu tourner ; les autres sont listés comme non faits | Chaque contrôle en échec : le champ, la valeur attendue, l'unité ; lancement indisponible | Sans objet | Contrôles et estimation inchangés : ils ne demandent aucun service externe |
| 4 | Aucun calcul : l'écran dit comment en lancer un | Calcul en attente ou en cours, progression réelle et avertissements | Calcul annulé ou interrompu : dernier instant enregistré, cause | Calcul échoué : la cause en mots du métier, le diagnostic en cause | Calcul terminé dont le résultat est marqué non convergé : les deux mentions sont visibles | La file est locale et reste complète |
| 5 | Aucun résultat : le terrain seul, et le lien vers le lancement | Champs en cours de lecture ; l'état du calcul est déjà affiché | Carte et courbes jusqu'au dernier instant enregistré, marquées partielles ; rien au-delà | Pas de carte ; la cause de l'échec et les diagnostics | Bandeau « non convergé », rendu distinct, diagnostics ouverts | Résultats affichés sans fond de carte, avec le bandeau qui le dit |
| 6 | Une seule variante : l'écran dit qu'il en faut deux, et comment dupliquer | Écarts en cours de calcul, tableau des hypothèses déjà visible | Une variante partielle : temps commun limité à son dernier instant, marqué | Comparaison impossible, par exemple sans grandeur commune : la raison | Écarts calculés avec un résultat non convergé portent sa marque | Inchangé, sans fond de carte |
| 7 | Aucun calcul : la fiche du modèle et la matrice restent lisibles | Diagnostics en cours de lecture | Diagnostics d'un calcul partiel, jusqu'au dernier instant | Diagnostics de l'échec, avertissements expliqués | Le critère non tenu, mis en tête | Inchangé : fiche, matrice et diagnostics sont locaux |
| 8 | Aucune étude locale : l'écran dit que la ligne est à l'étude | Scène en préparation | Surface libre partielle, marquée | Scène impossible : la raison | Marque « non convergé » sur la scène | Inchangé : aucun service externe |
| 9 | Le terrain seul, en vue plane | Champs en cours de lecture | Comme l'écran 5, en vue plane | Comme l'écran 5 | Comme l'écran 5 | Comme l'écran 5 |
