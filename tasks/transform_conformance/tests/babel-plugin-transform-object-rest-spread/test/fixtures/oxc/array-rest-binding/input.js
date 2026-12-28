const [first, ...{ 0: second, ...rest }] = values;
const [...[{ ...nested } = {}]] = items;
