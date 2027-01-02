import type { Texts } from '../index.ts'

export const runs: Texts['runs'] = {
  title: 'Calculs de cet ordinateur', intro: 'Consultez les calculs et les essais du logiciel enregistrés sur cet ordinateur.', compare: 'Comparer des variantes',
  history: 'Historique des calculs', count: many => `${many} ${many < 2 ? 'calcul' : 'calculs'}`, loading: 'Chargement de l’historique…', failed: 'Impossible de charger les calculs',
  none: 'Aucun calcul pour l’instant', noneHint: 'Préparez et lancez un calcul local, puis actualisez cette liste.',
  table: 'Tableau des calculs', id: 'Identifiant du calcul', state: 'État', queuedAt: 'Mis en attente le', queued: 'Mis en attente (UTC)', study: 'SHA-256 de l’étude',
  monitor: 'Suivre le calcul', waitingResources: 'En attente de ressources sur cet ordinateur',
  damaged: 'Abîmé', damagedHint: 'Ses fichiers sont illisibles. Les autres calculs ne sont pas touchés.',
  status: 'État du calcul', monitorFailed: 'Suivi du calcul non disponible', lastUpdate: 'Dernière mise à jour enregistrée.', retryMonitor: 'Reprendre le suivi',
  reading: 'Lecture de l’état du calcul…', waitingFirst: 'En attente des premières nouvelles du calcul.', warning: 'Avertissement du calcul.',
  requesting: 'Demande d’annulation…', requested: 'Annulation demandée', cancel: 'Annuler le calcul', stopping: 'En attente de l’arrêt du calcul.',
  openDiagnostics: 'Ouvrir les diagnostics', openResults: 'Ouvrir les résultats', simulated: 'Temps simulé', steps: 'Pas effectués',
  notes: {
    pending: '',
    complete: 'Le calcul a atteint la fin demandée. Examinez ses diagnostics avant d’interpréter les résultats.',
    partial: 'Le calcul s’est arrêté avant la fin demandée. Son dossier indique les instants disponibles.',
    failed: 'Examinez l’avertissement enregistré et les diagnostics du calcul avant de réessayer.',
    unconverged: 'Le calcul hydraulique a atteint sa limite de pas de temps. Examinez le bilan de volume et les réglages du pas de temps avant de réessayer.',
  },
  errors: {
    estimate: 'L’estimation décrit une autre étude. Vérifiez de nouveau avant de lancer un calcul.',
    progress: 'Le serveur local a renvoyé l’avancement d’un autre calcul.',
    cancel: 'Le serveur local n’a pas confirmé l’annulation.',
    exported: 'Le serveur local a renvoyé un export qui ne correspond pas à ce calcul.',
  },
  export: {
    open: 'Exporter', title: 'Exporter le calcul', none: 'Aucun instant enregistré n’est disponible.',
    preparing: name => `Préparation : ${name}…`, ready: name => `${name} : prêt à télécharger.`,
    formats: {
      series: { label: 'Séries CSV', download: 'Télécharger les séries CSV', detail: 'Séries temporelles des diagnostics, des sondes et des sections.' },
      fields: { label: 'Champs Zarr', download: 'Télécharger les champs Zarr', detail: 'ZIP contenant les champs calculés, au format Zarr v3.' },
      study: { label: 'Dossier de reprise', download: 'Télécharger le dossier de reprise',
        detail: 'ZIP contenant l’étude complète, les références des données d’entrée et l’archive vérifiée du calcul.' },
    },
  },
  variant: {
    open: 'Copier en variante', default: name => `${name} (variante)`,
    copyOf: 'Enregistrez une copie séparée de ', purpose: ', à modifier et à calculer dans la préparation.', name: 'Nom de la variante',
    create: 'Créer la variante', creating: 'Création de la variante…', saving: 'Enregistrement local de la variante.',
    presets: { 'reduced-inflow': 'Débit entrant réduit', 'reyran-roughness': 'Rugosité de Manning 0,045' },
    roughness: from => `Remplace dans la copie le coefficient de Manning par défaut, n = ${from} s/m⅓.`,
    inflow: (time, from, to) => `À ${time} s, le débit entrant à l’ouest passe de ${from} à ${to} m²/s.`,
    missing: 'Saisissez un nom pour la variante.', long: 'Utilisez 160 caractères au plus, sans caractère de contrôle.', same: 'Choisissez un nom différent de celui de l’étude d’origine.',
    notSaved: 'Le serveur local n’a pas renvoyé la variante enregistrée.', noPreset: 'La donnée préparée de l’exemple n’est pas disponible pour cette étude.',
  },
}
