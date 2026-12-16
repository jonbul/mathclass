// World overview with planets (cycle 34, player suggestion #15): the Learn page's "Planets | Map"
// switch, the planet grid and the single-world map (`/learn/world/<key>`).
const planets = {
  switchLabel: 'How to show your worlds',
  viewPlanets: 'Planets',
  viewMap: 'Map',
  gridTitle: 'Your worlds',
  starsOf: '{n} of {total} stars',
  starsShort: '{n}/{total}',
  stateCurrent: 'current world',
  stateCompleted: 'completed',
  stateLocked: 'locked',
  continue: 'Continue',
  completed: 'Completed',
  lockedHint: 'Finish world {n} to get here',
  lockedHintExam: 'Finish world {n} or skip it with its exam',
  back: 'All worlds',
  worldOf: 'World {n} of {total}',
  navLabel: 'Other worlds',
  prev: 'Previous',
  next: 'Next',
  prevLabel: 'Previous world: World {n}, {name}',
  nextLabel: 'Next world: World {n}, {name}',
  examHint: 'Or skip it with an exam',
  notFound: 'This world does not exist.',
}

export type PlanetsSchema = typeof planets
export default planets
