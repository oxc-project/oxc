declare namespace API {
  async function read(): Promise<void>;
  class Client {
    static async connect(): Promise<Client>;
  }
}
declare module "service" {
  export default async function start(): Promise<void>;
}
