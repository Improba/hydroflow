import type { Texts } from '../index.ts'

const edges = { north: 'nord', east: 'est', south: 'sud', west: 'ouest' }
const count = (many: number, one: string) => `${many} ${one}${many < 2 ? '' : 's'}`

export const draft: Texts['draft'] = {
  page: {
    title: 'Nouvelle étude', back: 'Études', name: 'Nom de l’étude', nameHint: 'Par exemple : Vallée nord, crue d’automne',
    saved: 'Enregistré au fur et à mesure. Vous pouvez fermer cette page.', saving: 'Enregistrement…', next: 'Suite : ', opening: 'Ouverture de votre étude…', unreadable: 'Impossible d’ouvrir cette étude',
    changed: what => `Cette étude a été modifiée ailleurs, par exemple par votre assistant${what && ` : ${what}`}. Vous voyez maintenant les dernières réponses.`,
    unsaved: what => `Non enregistré : ${what}`,
    understood: 'OK', resume: 'Reprendre votre dernière étude',
  },
  steps: {
    ground: { title: 'Terrain', question: 'Sur quel terrain l’eau coule-t-elle ?' },
    water: { title: 'Eau', question: 'Par où l’eau entre-t-elle, et par où sort-elle ?' },
    friction: { title: 'Frottement', question: 'À quel point le sol ralentit-il l’eau ?' }, question: { title: 'Question', question: 'Que voulez-vous savoir ?' },
    run: { title: 'Calcul', question: 'Prêt à lancer le calcul ?' },
  },
  answers: {
    name: 'nom de l’étude', terrain: 'fichier d’altitudes', bed: 'lit de la rivière', river: 'entrée de la rivière',
    discharge_m3_s: 'débit', river_slope: 'pente de la rivière', outlet: 'sortie de l’eau', outflow: 'au-delà du bord',
    start: 'eau au départ', friction: 'rugosité', duration_s: 'durée à simuler', depth_threshold_m: 'hauteur d’eau à surveiller', places: 'lieux à suivre',
  },
  map: {
    label: 'Carte du terrain', empty: 'La carte s’affichera ici', emptyNote: 'Choisissez un fichier d’altitudes pour commencer.', sizeNote: 'Choisissez d’abord la taille des mailles.',
    loading: 'Dessin du terrain…', problem: 'Impossible d’afficher la carte', move: 'Faites glisser pour déplacer la carte. Utilisez la molette pour zoomer.',
    first: 'Cliquez sur une extrémité de l’ouverture, au bord du terrain.', second: 'Cliquez maintenant sur l’autre extrémité.',
    far: 'C’est loin du bord. Cliquez près du bord du terrain.',
    corner: 'Cliquez sur un coin de la partie à garder.', opposite: 'Cliquez maintenant sur le coin opposé.', cornerHere: 'Premier coin',
    place: 'Cliquez sur le lieu, sur la carte.', cancel: 'Annuler', start: 'Première extrémité', river: 'Entrée de l’eau', outlet: 'Sortie de l’eau', here: 'Ici',
  },
  ground: {
    file: 'Fichier d’altitudes', fileHint: 'Un GeoTIFF, ou un ZIP qui en contient un, en coordonnées Lambert-93. Il reste sur cet ordinateur.',
    source: 'D’où vient-il ?', licence: 'Licence', date: 'Date des données', dateHint: 'L’année suffit : 2026, 2026-03 ou 2026-03-13.', vertical: 'À partir de quoi les altitudes sont-elles mesurées ?',
    verticalNote: 'Ce fichier ne dit pas à partir de quoi ses altitudes sont mesurées. Studio ne lit que le système NGF-IGN69. Dites comment vous savez qu’il s’applique.',
    use: 'Utiliser ce terrain', reading: 'Lecture du fichier…', replace: 'Choisir un autre fichier', keep: 'Garder ce terrain',
    facts: (part, width, height, cell, low, high) =>
      `${part ? 'Partie gardée' : 'Terrain entier'} : ${width} × ${height} m, en mailles de ${cell} m. Altitudes de ${low} à ${high} m.`,
    limits: (west, east, south, north) => `Est de ${west} à ${east}, nord de ${south} à ${north}.`,
    large: 'Ce terrain est grand. Choisissez la taille des mailles.', long: 'Ce terrain est trop grand. Gardez-en seulement une partie.',
    effect: 'Chaque maille ne garde qu’une altitude, la moyenne du terrain qu’elle couvre. De grandes mailles effacent les digues et les lits étroits. De petites mailles allongent le calcul.',
    size: metres => `${metres} m`, count: cells => `${cells} mailles`, resize: 'Changer la taille des mailles', finer: 'Cette partie permet des mailles plus fines',
    part: 'Garder seulement une partie', show: 'Montrer sur la carte', type: 'Ou saisir ses limites, en mètres :', west: 'Ouest', east: 'Est', south: 'Sud', north: 'Nord',
    keepPart: 'Garder cette partie', whole: 'Revenir au terrain entier',
    lost: names => `Ce choix laisse ces réponses en dehors du terrain. Elles vous seront redemandées : ${names}.`, sure: 'Continuer', stay: 'Ne rien changer',
    bed: 'Ces altitudes comprennent-elles le lit de la rivière ?', yes: 'Oui', no: 'Non',
    bedSource: 'Comment le savez-vous ?', bedAssumption: 'Que montrent-elles dans la rivière ?', bedAssumptionHint: 'Par exemple : la surface de l’eau le jour du levé.',
  },
  water: {
    river: 'Entrée de l’eau', outlet: 'Sortie de l’eau', show: 'Montrer sur la carte', again: 'Montrer de nouveau',
    typed: 'Ou saisir sa position', edge: 'Quel côté ?', sides: { north: 'Nord', east: 'Est', south: 'Sud', west: 'Ouest' }, from: 'De (m)', to: 'À (m)',
    range: (low, high) => `Ce côté va de ${low} à ${high} m.`,
    opening: (drawn, open, cell, edge) => drawn === open
      ? `${open} m ouverts sur le côté ${edges[edge]}.`
      : `${drawn} m dessinés, ${open} m ouverts sur le côté ${edges[edge]} : le calcul utilise des mailles entières de ${cell} m.`,
    flood: curve => `Le débit change au cours du temps : ${curve}. Un nombre saisi ci-dessous le remplace.`, known: curve => `Le niveau d’eau y est connu : ${curve}. Un choix ci-dessous le remplace.`,
    discharge: 'Débit (m³/s)', dischargeHint: 'De toute la rivière, et non par mètre de largeur.',
    slopeBefore: 'Pente de la rivière avant le bord, si vous la connaissez', slopeBeforeField: 'Pente (m/m)',
    slopeBeforeHint: 'Par exemple 0,002, soit 2 m de descente sur 1 km. Sans elle, le niveau d’eau à l’entrée de la rivière peut être trop bas.',
    after: 'Qu’y a-t-il au-delà du bord ?', goesOn: 'La rivière continue, avec une pente', slope: 'Pente après le bord (m/m)',
    slopeHint: 'Par exemple 0,002, soit 2 m de descente sur 1 km.', free: 'Rien ne retient l’eau',
    start: 'Au départ', dry: 'Le terrain est sec', wet: 'Il y a déjà de l’eau',
    level: 'Niveau d’eau (m)', levelHint: 'Dans le même système d’altitude que le terrain. Tous les creux sous ce niveau sont remplis.',
  },
  curve: {
    range: (low, high) => `de ${low} à ${high}`, peak: time => `pointe après ${time}`, top: time => `au plus haut après ${time}`,
    millions: value => `${value} ${/^1(,|$)/u.test(value) ? 'million' : 'millions'} de m³`,
  },
  friction: {
    title: 'Frottement du sol', roughness: 'Le sol ralentit l’eau', none: 'Pas de frottement', noneNote: 'L’eau ira trop vite et restera trop basse.',
    n: 'Rugosité (coefficient de Manning n, s/m^1/3)', nHint: 'À quel point la surface ralentit l’eau : d’environ 0,02 pour un sol lisse à 0,1 pour une végétation dense. Vous hésitez ? Demandez à quelqu’un qui connaît la rivière.',
    source: 'D’où vient cette valeur ?',
  },
  question: {
    duration: 'Durée à simuler', unit: 'Unité', min: 'minutes', h: 'heures', s: 'secondes', threshold: 'Compter le temps au-dessus de cette hauteur d’eau (m)',
    places: 'Lieux à suivre', placesHint: 'Vous y obtenez la hauteur d’eau maximale.',
    add: 'Ajouter un lieu', none: 'Aucun lieu pour l’instant', noneSaved: 'Aucun lieu à suivre.', name: 'Nom du lieu', easting: 'Abscisse est (m)', northing: 'Ordonnée nord (m)',
    save: 'Enregistrer ce lieu', remove: 'Retirer', removeOutside: names => `Retirer tous les lieux en dehors du terrain : ${names}`, where: 'Cliquez sur la carte, ou saisissez la position.',
  },
  run: {
    missing: many => `${count(many, 'réponse')} ${many < 2 ? 'manquante' : 'manquantes'} :`, incomplete: 'Pas encore complet',
    estimating: 'Estimation du temps de calcul…', time: length => `Temps de calcul estimé sur cet ordinateur : ${length}.`,
    seconds: 'quelques secondes', about: time => `environ ${time}`, between: (low, high) => `entre ${low} et ${high}`,
    unknown: 'Impossible de dire à l’avance combien de temps prendra ce calcul : le terrain est sec au départ, et tout dépend de l’eau qui entrera. Vous pourrez l’arrêter à tout moment.',
    run: 'Lancer le calcul', starting: 'Démarrage…', notes: many => `Remarques (${many})`,
    ground: (size, cell, bed) => `${size}, mailles de ${cell} m, lit de la rivière ${bed ? 'compris' : 'non compris'}`,
    water: (flow, into, out, start) => `Entrée ${into} : ${flow}. Sortie ${out}. ${start}.`, level: (out, level) => `${out}, niveau ${level}`,
    wet: level => `Eau déjà présente, jusqu’à ${level} m`,
    through: (width, edge) => `sur ${width} m du côté ${edges[edge]}`,
    roughness: (n, source) => `Manning ${n}, d’après « ${source} »`,
    question: (time, depth, places) => `${time}, temps au-dessus de ${depth} m, ${places < 2 ? `${places} lieu` : `${places} lieux`}`,
  },
  result: {
    title: 'Ce qui s’est passé dans vos lieux', reading: 'Lecture du résultat…', edit: 'Changer une réponse et relancer le calcul', notes: 'Remarques', study: 'Étude calculée : ', stale: 'Vos réponses ont changé depuis ce calcul. Ce résultat porte sur l’étude telle qu’elle était.', legend: 'Hauteur d’eau maximale aux instants enregistrés', more: 'Courbes et autres cartes',
    dry: 'Resté à sec.', highest: (depth, when) => `Hauteur d’eau maximale : ${depth}, ${when} après le départ.`,
    most: (depth, note) => `Hauteur d’eau maximale : ${depth}. ${note}`,
    never: depth => `Jamais au-dessus de ${depth} m.`, above: (depth, time) => `Au-dessus de ${depth} m pendant ${time}.`,
    open: (depth, time) => `Au-dessus de ${depth} m pendant au moins ${time} : encore au-dessus à la fin.`,
    stopped: time => `Le calcul s’est arrêté avant la fin, après ${time}.`, film: 'moins de 0,01 m', metres: value => `${value} m`,
    caution: 'Calcul expérimental, à ne pas utiliser pour des décisions de sécurité : la hauteur d’eau maximale peut être trop forte là où une vague raide frappe un mur ou rencontre une eau lente.',
  },
  refused: {
    number: 'Saisissez un nombre, par exemple 1234,5 ou 1234.5.', incomplete: label => `Pas encore enregistré. Reste à remplir : ${label}`, waiting: 'Pas encore enregistré.',
    conflict: 'Cette réponse a été modifiée ailleurs. Votre saisie n’est pas enregistrée.', now: saved => `La réponse enregistrée est maintenant : ${saved ?? 'aucune'}.`, keep: 'Enregistrer ma saisie', retry: 'Réessayer', drop: 'Abandonner ma saisie',
    moved: 'L’étude vient de changer. Vérifiez-la, puis relancez le calcul.',
  },
}
