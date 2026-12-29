declare class Client {
  async(): Promise<void>;
}
async function read(value: string): Promise<string>;
async function read(value: string) { return value; }
