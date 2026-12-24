class User extends Model {
  constructor(public override id: number) {
    super();
  }
  override changed() {
    this.#save();
  }
  #save() {
    console.log("saved");
  }
}
