class UserEvent extends Event {
  constructor(public type: string) {
    super(type);
  }
}
