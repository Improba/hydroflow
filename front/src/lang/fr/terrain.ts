import type { Texts } from '../index.ts'

export const terrain: Texts['terrain'] = {
  bed: {
    names: { none: 'Lit non déclaré', bathymetry: 'Bathymétrie fournie', assumption: 'Lit supposé' },
    current: 'Déclaration actuelle du lit', hint: 'Indiquez comment les altitudes représentent le lit de la rivière.', edit: 'Modifier la déclaration du lit', declare: 'Déclarer le lit', save: 'Enregistrer la déclaration', discard: 'Abandonner les modifications',
    loaded: 'Repris de la déclaration actuelle de l’étude.', startAssumed: 'Commencez par une hypothèse, tant que vous ne pouvez pas citer une bathymétrie déjà comprise dans la grille.',
    declaration: 'Déclaration du lit', assumption: 'Hypothèse', explicit: 'Pour cette surface, il faut décrire explicitement comment elle représente le lit de la rivière.',
    source: 'Source de la bathymétrie', description: 'Hypothèse sur le lit', cite: 'Citez le levé du lit déjà compris dans ces altitudes, et sa référence verticale.',
    explain: 'Expliquez comment les altitudes représentent le lit, y compris le traitement des surfaces d’eau levées.',
  },
  confirm: {
    title: 'Confirmer la nouvelle grille', resets: 'Cette grille remet à zéro les données liées au terrain', water: 'L’eau et le débit au départ sont remis à zéro partout. Modifiez ce départ à sec et au repos dans « Écoulement ».',
    walls: 'Les quatre bords redeviennent des murs, car les conditions aux limites du nouveau site sont à redéfinir.', zones: 'Les zones de Manning liées à l’ancienne grille sont effacées. La rugosité par défaut de l’étude s’applique partout.',
    fine: 'Les zones fines et leur terrain sont effacés. Leurs contours appartiennent à l’ancienne grille.', places: 'Les sondes, sections et ouvrages hydrauliques précédents sont effacés. Placez les points d’observation sur la nouvelle grille.',
    apply: 'Remplacer le terrain de l’étude', back: 'Retour à la source',
  },
  editor: {
    synthetic: 'Terrain synthétique', current: 'Terrain actuel de l’étude', replace: 'Remplacer le terrain', discard: 'Abandonner le remplacement',
    replaced: 'Terrain de l’étude remplacé. Vérifiez le domaine et les conditions d’écoulement avant le calcul.',
  },
  facts: {
    transformations: {
      extract_zip_member: 'Fichier extrait du ZIP', map_no_data_to_missing: 'Valeurs sans donnée converties en altitudes manquantes', mosaic_tiles: 'Dalles assemblées',
      clip_to_extent: 'Découpe à l’emprise demandée', block_average: 'Altitudes de la source moyennées par blocs',
    },
    evidence: { epsg_geo_key: 'Code EPSG lu dans la GeoKey du GeoTIFF', ign_lambert93_citation: 'Mention IGN Lambert-93 dans le GeoTIFF' },
    noProvenance: 'L’étude n’indique pas la provenance du terrain.', provenance: 'Provenance de la source', licence: 'Licence', edition: 'Date d’édition', attribution: 'Attribution',
    sourceEvidence: 'Justificatifs de la source', tile: index => ` · dalle ${index}`, projectionEvidence: 'Justificatif de projection', datumEvidence: 'Justificatif de référence verticale', fromFile: 'Lu dans le GeoTIFF',
    member: 'Fichier du ZIP', url: 'Adresse de la source', licenceUrl: 'Adresse de la licence', changes: 'Transformations', native: 'Valeurs d’origine',
    inputDigest: 'SHA-256 du fichier', rasterDigest: 'SHA-256 du raster', importDigest: 'SHA-256 de l’import',
    grid: 'Grille', projection: 'Projection', datum: 'Référence verticale', unknown: 'Inconnue', range: 'Altitudes', valid: 'Mailles valides', missing: 'Mailles manquantes',
    between: (low, high) => `${low} à ${high} m`, across: (many, rows) => ` sur ${rows} ${many < 2 ? 'ligne' : 'lignes'}`,
    noData: 'Valeur sans donnée', noDataBounds: 'Étendue sans donnée',
    block: (left, right, first, last) => `Colonnes ${left} à ${right}, lignes ${first} à ${last}, dans l’ordre du raster.`,
    placement: 'Position de la grille', easting: 'Limites est-ouest', northing: 'Limites nord-sud', registration: 'Point de calage', centre: 'Centre de maille', corner: 'Coin de maille',
    order: 'Ordre des lignes', northFirst: 'Du nord au sud', southFirst: 'Du sud au nord',
  },
  extent: {
    title: 'Emprise demandée · Lambert-93',
    fields: { min_easting_m: 'Abscisse ouest (m)', max_easting_m: 'Abscisse est (m)', min_northing_m: 'Ordonnée sud (m)', max_northing_m: 'Ordonnée nord (m)' },
  },
  file: {
    title: 'Importer un terrain local', form: 'Source locale du terrain', file: 'Fichier d’altitudes', fileHelp: 'Un GeoTIFF à une bande, ou un ZIP qui en contient un, jusqu’à 64 Mio. Le fichier reste sur cet ordinateur.',
    source: 'Source du terrain', date: 'Date d’édition de la source', dateHelp: 'Utilisez la date donnée par le producteur : 2026, 2026-03 ou 2026-03-13.', references: 'Justificatifs de référence',
    vertical: 'Justificatif de référence verticale', verticalHelp: 'Si le fichier ne donne pas la référence des altitudes, citez la source qui confirme NGF-IGN69 (EPSG:5720), en mètres.',
    digest: 'SHA-256 attendu', digestHelp: 'Facultatif. Empreinte du fichier d’origine, tirée d’une source de confiance.', inspect: 'Examiner le fichier', inspected: 'Fichier examiné',
    gaps: 'Choisissez une zone où toutes les altitudes sont présentes. Une grille avec des mailles manquantes ne peut pas servir au calcul.', gridForm: 'Grille importée et lit', crop: 'Choisir une zone plus petite',
    cropHelp: 'Au départ, tout le raster est pris. Choisissez une zone plus petite pour n’utiliser qu’une partie du levé.', edges: 'Au départ, les limites du raster source. Saisissez une emprise plus petite pour la réduire à des mailles sources entières.',
    block: 'Mailles sources par côté de maille', blockHelp: 'Une maille source par maille garde la résolution d’origine. Des blocs plus grands font la moyenne des altitudes.', prepare: 'Préparer la nouvelle grille',
  },
  ign: {
    title: 'Utiliser un terrain IGN', form: 'Source de terrain IGN enregistrée', about: 'IGN LiDAR HD · Couverture enregistrée des gorges du Reyran · Licence Ouverte 2.0. Hors ligne, utilisez les données vérifiées déjà présentes.',
    sample: 'Utiliser l’emprise d’exemple du Reyran', sampleNote: 'Emprise de l’exemple documenté du Reyran, dans la couverture IGN enregistrée.', size: 'Taille de maille obtenue (m)',
    sizeHelp: 'L’exemple enregistré du Reyran utilise des mailles de 5 m. Saisissez un multiple du pixel d’origine, 0,5 m.', cache: 'Utiliser les données vérifiées', online: 'Téléchargement en ligne',
    onlineNote: 'En acceptant, vous autorisez le service local à envoyer les limites des dalles enregistrées manquantes à la Géoplateforme de l’IGN (data.geopf.fr). Votre rectangle est découpé sur cet ordinateur.',
    download: 'Télécharger les dalles IGN manquantes',
  },
  work: {
    reading: 'Lecture et vérification du fichier d’altitudes…', decoding: 'Décodage du fichier vérifié…', uploading: percent => `Envoi au service local · ${percent} %`,
    preparing: 'Préparation de la nouvelle grille…', fetching: 'Vérification des données présentes et téléchargement des dalles manquantes…', cache: 'Vérification des données IGN déjà présentes…',
  },
  errors: {
    bounds: 'Saisissez des limites Lambert-93 où l’ouest est inférieur à l’est, et le sud inférieur au nord, par exemple 1003000,25.', bed: 'Saisissez une déclaration du lit non vide, de 160 caractères au plus, sans caractère de contrôle.',
    cell: 'Saisissez une taille de maille supérieure à zéro, par exemple 2,5.', group: 'Saisissez le nombre de mailles à regrouper, un entier supérieur à zéro.',
    choose: 'Choisissez un fichier d’altitudes local.', source: 'Saisissez la source du terrain et sa licence.', digits: 'Saisissez les 64 chiffres hexadécimaux du SHA-256 attendu.',
    gaps: 'Il manque des altitudes dans le raster. Choisissez une zone plus petite, entièrement couverte, ou importez un autre fichier.', size: 'Choisissez un fichier d’altitudes non vide, de 64 Mio au plus.',
    digest: 'Le SHA-256 attendu ne correspond pas au fichier choisi. Vérifiez l’empreinte ou choisissez un autre fichier.', upload: 'Le serveur local a renvoyé un accusé de réception non valide.',
  },
}
