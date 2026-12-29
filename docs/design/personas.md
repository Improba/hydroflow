# Personas

> État au 29 décembre 2026. Six utilisateurs types, pour guider les maquettes, les parcours et les tests d'usage. Ils complètent le tableau des utilisateurs de [PRODUCT.md](../PRODUCT.md) (section 1.2) sans le remplacer.
> Ces personas sont fictifs. Le premier s'inspire d'un échange réel, rendu anonyme ; les cinq autres sont des hypothèses de travail. Dans chaque fiche, « relevé » désigne ce qui vient d'un échange réel, « hypothèse » ce qui reste à confirmer auprès d'un utilisateur.
> Une fonctionnalité ne se justifie pas par un persona : elle se justifie par une ligne de PRODUCT.md. Les personas servent à décider comment la montrer.

## Vue d'ensemble

| Persona | Métier | Sa question type | Ce qu'il regarde d'abord | Surface principale |
|---|---|---|---|---|
| Hélène | Experte en sûreté des ouvrages, chez un exploitant de barrages | Que se passe-t-il à l'aval si l'ouvrage cède, et que subit l'ouvrage quand il évacue une crue ? | Les preuves et les limites, avant le résultat | Interface, puis rapport |
| Karim | Hydraulicien fluvial, en bureau d'études | Où va l'eau, à quelle hauteur, pour cette crue et pour cet aménagement ? | La carte et les courbes aux points sensibles | Interface |
| Lucie | Ingénieure d'études, deux ans d'expérience | Laquelle de ces deux variantes est la meilleure, et pourquoi ? | La comparaison côte à côte | Interface |
| Mathieu | Ingénieur de calcul, en recherche et développement | Puis-je rejouer cent calculs à l'identique et faire confiance au chiffre ? | Le fichier d'étude, le manifeste, les temps de calcul | Ligne de commande, API |
| Nadia | Responsable d'études, qui signe le rapport sans lancer le calcul | Puis-je m'appuyer sur ce résultat, et que dois-je dire de ses limites ? | La synthèse, l'état de validation, les hypothèses | Interface en lecture, rapport |
| Thomas | Ingénieur qui confie ses tâches répétitives à un agent IA | L'agent peut-il préparer, lancer et documenter l'étude sans que je perde la main ? | Ce que l'agent s'apprête à faire, puis ce qu'il a fait | MCP, puis interface |

## Hélène, experte en sûreté des ouvrages

| | |
|---|---|
| Qui | Vingt ans de métier. Elle travaille dans le centre d'ingénierie d'un exploitant de barrages hydroélectriques, et répond de la sûreté d'ouvrages en service |
| Relevé | Son équipe fait beaucoup de calculs scientifiques complexes, par éléments finis ou en mécanique des fluides à surface libre en trois dimensions, avec des suites généralistes du commerce et un code de mécanique ouvert. Ce sont des calculs de barrage et des calculs mécaniques (vannes, turbines). Elle se dit intéressée par ce que des agents IA peuvent apporter à l'ingénierie hydraulique |
| Ses questions (hypothèse) | L'onde de rupture et l'inondation à l'aval. La capacité d'un évacuateur de crues. L'écoulement sous une vanne et les efforts qu'il exerce. Le comportement d'un ouvrage pour une crue plus forte que prévu |
| Ce qui la freine (hypothèse) | La préparation d'un calcul 3D prend des jours. Les calculs sont longs, donc peu de variantes. Chaque étude repart presque de zéro. Justifier un résultat dans un dossier de sûreté demande de tout retracer à la main |
| Ce qu'elle attend | Savoir exactement ce que le modèle sait faire et ce qu'il ne sait pas faire. Un résultat qui porte ses preuves. La possibilité de passer du territoire à l'ouvrage sans changer d'outil |
| Ce qui la ferait s'arrêter | Un outil qui présente un calcul 2D comme une étude d'ouvrage. Un rendu flatteur sans diagnostic. Une physique non qualifiée activée en silence |
| Ce que la maquette doit lui montrer | Le domaine de validité à côté du résultat. La fiche du modèle et la matrice de validation à un clic. La distinction entre mesuré, calculé et supposé. Pour l'étude locale : coupes, sondes, surface libre |
| Domaines de PRODUCT.md | 4.2, 4.4, 4.11 |

## Karim, hydraulicien fluvial

| | |
|---|---|
| Qui | Douze ans en bureau d'études. Il mène des études d'inondation et d'aménagement de cours d'eau pour des collectivités |
| Ses outils (hypothèse) | Un code 2D ouvert, un code 1D, un système d'information géographique, des tableurs. Il connaît bien les maillages et le calage du frottement |
| Ses questions | Les hauteurs et les vitesses pour une crue donnée. L'effet d'une digue, d'un remblai, d'un recalibrage. Les durées de submersion |
| Ce qui le freine (hypothèse) | Récupérer et nettoyer le terrain. Construire le maillage. Relancer après chaque modification. Tenir le budget d'heures de l'étude |
| Ce qu'il attend | Partir d'une zone sur la carte et avoir un premier calcul dans l'heure. Retrouver ses repères : unités, légendes, profils en long, hydrogrammes. Exporter vers ses outils |
| Ce qui le ferait s'arrêter | Ne pas pouvoir fixer lui-même le frottement ou les conditions aux bords. Un fond de rivière inventé sans le dire. Un export qu'il ne peut pas relire ailleurs |
| Ce que la maquette doit lui montrer | L'import du terrain avec ses lacunes. L'hypothèse de fond du lit, visible. La carte, le curseur de temps, les courbes synchronisées, la coupe. L'estimation du temps de calcul avant de lancer |
| Domaines de PRODUCT.md | 4.1, 4.2, 4.6, 4.7 |

## Lucie, ingénieure d'études

| | |
|---|---|
| Qui | Deux ans d'expérience. Elle réalise les calculs que Karim ou Nadia cadrent, et prépare les figures du rapport |
| Ses questions | Comparer deux variantes d'un aménagement. Savoir si un écart est réel ou dû au réglage du calcul |
| Ce qui la freine (hypothèse) | Elle découvre encore le métier et l'outil en même temps. Elle n'ose pas toucher aux réglages avancés. Elle perd du temps à refaire les mêmes figures |
| Ce qu'elle attend | Un parcours qui la guide sans décider à sa place. Des valeurs par défaut expliquées. Une comparaison qui dit ce qui diffère entre deux études |
| Ce qui la ferait s'arrêter | Un message d'erreur qui ne dit pas quoi corriger. Un réglage caché dont dépend le résultat |
| Ce que la maquette doit lui montrer | L'exemple prêt à calculer. Le contrôle de l'étude avant le lancement, avec ce qu'il faut corriger. La duplication en variante. La comparaison : côte à côte, carte d'écart, tableau des hypothèses qui diffèrent |
| Domaines de PRODUCT.md | 4.1, 4.6, 4.7 |

C'est le persona du parcours de dix minutes : ouvrir un exemple, lancer un calcul, lire une courbe, comparer deux variantes.

## Mathieu, ingénieur de calcul

| | |
|---|---|
| Qui | Docteur en mécanique des fluides numérique. Il travaille dans une équipe de recherche et développement, écrit des scripts, lance des campagnes sur un cluster |
| Ses questions | Combien de mailles et combien de temps. Le résultat est-il le même sur une autre machine. Quel cas de validation couvre mon usage |
| Ce qui le freine (hypothèse) | Des outils pilotables seulement à la souris. Des formats fermés. Des résultats impossibles à rejouer six mois plus tard |
| Ce qu'il attend | Un fichier d'étude lisible, une ligne de commande sans question posée, des sorties dans un format ouvert, un manifeste complet. Les cas de validation, leurs seuils et leurs échecs |
| Ce qui le ferait s'arrêter | Un écart inexpliqué entre deux exécutions. Une performance annoncée sans mesure. Un seuil de validation déplacé |
| Ce que la maquette doit lui montrer | Peu d'écrans : il vit dans le terminal. La matrice de validation, les diagnostics d'un calcul, la file des calculs et leurs ressources |
| Domaines de PRODUCT.md | 4.5, 4.8, 4.9, 4.11 |

## Nadia, responsable d'études

| | |
|---|---|
| Qui | Elle dirige une équipe d'études, relit et signe les rapports, parle au client. Elle a été hydraulicienne, elle ne lance plus de calcul |
| Ses questions | Le résultat est-il solide. Quelles hypothèses dois-je assumer devant le client. Combien de temps et d'argent pour une variante de plus |
| Ce qui la freine (hypothèse) | Elle dépend de ce que l'ingénieur lui résume. Elle ne voit ni les hypothèses ni les limites sans ouvrir le modèle |
| Ce qu'elle attend | Ouvrir une étude en lecture et comprendre en quelques minutes : ce qui a été calculé, avec quelles données, ce qui est validé, ce qui ne l'est pas |
| Ce qui la ferait s'arrêter | Un outil qui ne distingue pas un résultat partiel d'un résultat valide. Un jargon qu'elle doit faire traduire |
| Ce que la maquette doit lui montrer | Une vue de lecture : la synthèse de l'étude, la provenance des données, l'état de validation, les avertissements, la comparaison des variantes |
| Domaines de PRODUCT.md | 4.7, 4.11 |

C'est aussi la lectrice type du `README.md` : elle doit comprendre à quoi sert l'outil sans connaître son vocabulaire.

## Thomas, ingénieur qui travaille avec un agent IA

| | |
|---|---|
| Qui | Ingénieur d'études à l'aise avec les outils numériques. Il a pris l'habitude de confier à un agent IA la préparation des données, les séries de calculs et la mise en forme |
| Ses questions | L'agent peut-il mener l'étude de bout en bout. Puis-je voir ce qu'il va faire avant qu'il le fasse. Puis-je rejouer exactement ce qu'il a fait |
| Ce qui le freine (hypothèse) | Les logiciels de calcul ne se pilotent pas par un agent, ou alors par des détours fragiles. Il doit vérifier à la main que l'agent n'a rien inventé |
| Ce qu'il attend | Les mêmes opérations que dans l'interface, offertes à l'agent. Un plan d'exécution visible avant tout calcul coûteux. Des résultats qui viennent du moteur, jamais du texte de l'agent |
| Ce qui le ferait s'arrêter | Un agent qui modifie une hypothèse sans le signaler. Un calcul lancé deux fois. Un chiffre dont on ne sait pas s'il vient du calcul |
| Ce que la maquette doit lui montrer | Le journal de ce que l'agent a fait sur l'étude. Les hypothèses modifiées. L'étude préparée par l'agent, ouverte dans le studio comme n'importe quelle autre |
| Domaines de PRODUCT.md | 4.8 à 4.11 |

## Comment s'en servir

- **Maquettes.** Chaque écran dit pour quel persona il est conçu en premier, et ce que les autres doivent y retrouver. Un écran qui ne sert aucun persona est à justifier ou à retirer.
- **Tests d'usage.** Les missions confiées aux agents testeurs sont écrites avec les mots de ces personas. Trois d'entre eux portent les missions du premier démonstrateur : Lucie (le parcours de dix minutes), Karim (une étude sur un terrain réel), Nadia (la lecture d'une étude sans la lancer).
- **Priorité.** En cas de conflit entre deux personas sur un écran, la règle du produit tranche : l'outil ne décide pas à la place de l'ingénieur, et un résultat ne se montre jamais sans ses limites.
- **Révision.** Une hypothèse confirmée ou démentie par un utilisateur réel se corrige ici, avec sa date. Les personas ne remplacent pas un retour d'utilisateur.
