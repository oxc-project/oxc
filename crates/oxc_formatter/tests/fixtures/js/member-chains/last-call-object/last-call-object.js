// https://github.com/oxc-project/oxc/issues/27185
const { error } = await client.from("sent_messages").insert({ id: sid, account_id: accountId, subject: "x", body: "x", message_id: id });
const fetchMock = vi.fn().mockResolvedValue(res({ success: true, data: [{ roomTypeID: "rt1", rooms: [{ roomID: "u1", roomName: "101" }] }] }));
await db.insert(users).values(ids.map((id) => ({ id: `${id}-user`, name: "starter", ownerId: id, status: "active", role: "admin" })));
model = types.model({ something: mxSomething }).volatile((self) => ({ loading: false, savingStatus: "idle", undoDisabled: false }));

// No object breaks when split
const { error } = await client.from("sent_messages").insert({ id: sid, subject: "hello" });
const stat = vi.spyOn(fs, "stat").mockRejectedValueOnce(Object.assign(new Error("permission denied"), { code: "EACCES" }));
const { error } = await client.from("sent_messages").insert({ id: sid, account_id: accountId, subject: "x" }, { returning: true, more: 1 });
streams.get(endpoint)?.enqueue(encoder.encode(`event: message\ndata: ${JSON.stringify({ jsonrpc: "2.0", id: message.id, result })}\n\n`));

// The line up to the object does not fit
const { error } = await someVeryLongClientNameForTheDatabase.from("sent_messages_with_a_long_table_name").insert({ id: sid, account_id: accountId, subject: "x", body: "x", message_id: id, recipient_count: count });

// Split anyway: an object breaks before the last call, or a call before it has a function
const model = types.model({ something: mxSomething, aaaaaaaaaaaaaa: 1, bbbbbbbbbbbbbbbbbb: 2, cccccccccccccc: 3 }).foo().volatile({ loading: false, savingStatus: "idle", undoDisabled: false, aiFocused: false });
items.map((x) => x).send({ loading: false, savingStatus: "idle", undoDisabled: false, aiFocused: false });

// Nested
a.b().c(d.e().f(g.h().i({ loading: false, savingStatus: "idle", undoDisabled: false, aiFocused: false, online: true })));

// A comment pending when the split is tried
const x = // comment
  client.from("sent_messages").insert({ id: sid, account_id: accountId, subject: "x", body: "x", message_id: id });

// Broken in the source
const { error } = await client.from("sent_messages").insert({
  id: sid, subject: "hello" });
const { error } = await client.from("sent_messages").insert({
  id });
client.get().send({
  veryLongPropertyName: someLongValue, otherLongProperty: 42, anotherOne: 1 }, x, { ok: true });
promise.first(a).second(b).then({
  a: 1 }, () => { foo(); });
