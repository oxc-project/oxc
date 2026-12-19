const result = items.slice(0, limit).map(item => ({key: item.id, name: item.name, description: item.description, price: item.price}));

const schema = s.array().items(s.string(), s.object({name: s.string().required(), amount: s.number().positive(), description: s.string().optional(), unit: s.string()}));

const short = items
  .slice(0, limit)
  .map(item => ({ key: item.id }));
