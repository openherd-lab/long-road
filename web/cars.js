// The cars the menu shows, and who made them. To add one, add it here, by the name it has in the address
// (`?car=`, see quality.js). The first is the one everybody starts with; on the race track that's the last.
import { WAYS, here } from './been.js';
import { jump } from './jump.js';
import { car as driven, keepCar, onTrack } from './quality.js';

/** From crates/car/src/make.rs and its tests. The two coupes drive alike. */
const FIGURES = [['136 kW', 'power'], ['1150 kg', 'weight'], ['6.7 s', '0 to 100 km/h'], ['230 km/h', 'top speed']];

const HEAVY = [['202 kW', 'power'], ['1450 kg', 'weight'], ['5.5 s', '0 to 100 km/h'], ['38 m', '100 km/h to a stop']];

const RACING = [['430 kW', 'power'], ['1300 kg', 'weight'], ['3.0 s', '0 to 100 km/h'], ['280 km/h', 'top speed']];

export const CARS = [
  { id: 'howl', name: 'Iron Howl V8', by: 'A worn pickup with its engine out in the open, modelled by dark_igorek', figures: HEAVY },
  { id: 'ironvale', name: 'Ironvale GT', by: 'A muscle coupe from 1969, modelled by TimBorozdin', figures: FIGURES },
  { id: 'concept', name: 'Concept 004', by: 'Modelled by Eric Chadwick, after a free concept car by Unity Fan', figures: FIGURES },
  { id: 'racer', name: 'Race car', by: 'For the race track, but it goes anywhere. Modelled by toddeppe', figures: RACING },
];
if (onTrack) CARS.unshift(CARS.pop());

/** The one on the road; none if the address asks for one that isn't listed. */
export const car = CARS.find(({ id }) => id === driven);

const [LONG, LAP] = [WAYS.indexOf('long'), WAYS.indexOf('lap')];
/** The names of the roads in the address, in the order of `WAYS`. */
const PLACES = [null, 'side', 'track'];

/** The game begins anew with another one, on the road you're on, and comes back to where the menu was. */
export function take(id) {
  keepCar(id);
  const address = new URL(location.href);
  address.searchParams.set('car', id);
  if (PLACES[here.way]) address.searchParams.set('place', PLACES[here.way]);
  else address.searchParams.delete('place');
  address.hash = 'car';
  location.assign(address);
}

const there = () => here.way === LAP;
/** Where the menu offers to go: to the race track, and from there back to the long road. */
export const elsewhere = () => (there() ? 'The long road' : 'Race track');
/** Goes there at once, to where it begins. */
export const goThere = () => (there() ? jump(LONG, 6) : jump(LAP, 0));

/** The page of the menu to come back to, once. */
export function cameBack() {
  const address = new URL(location.href);
  const page = address.hash.slice(1);
  if (page) {
    address.hash = '';
    history.replaceState(null, '', address);
  }
  return page;
}
