class UserEvent extends Event {
  constructor(public type: string) {
    super(type);
  }
}
console.log(new UserEvent("login").type);
