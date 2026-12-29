// Client for the TypeScript content mapper protocol: JSON-RPC over stdio.
// https://github.com/microsoft/TypeScript/blob/main/docs/content_mappers/impl_content_mappers.md

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** Start the content mapper that the package in `directory` provides. */
export async function startMapper(directory, configFileName, compilerOptions) {
  const manifest = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
  const [command, ...args] = manifest.typescript.contentMapper.exec;
  const child = spawn(command, args, { cwd: directory, stdio: ["pipe", "pipe", "inherit"] });

  const pending = new Map();
  let nextId = 0;
  const request = (method, params) =>
    new Promise((resolve, reject) => {
      const id = ++nextId;
      pending.set(id, { resolve, reject });
      const body = JSON.stringify({ jsonrpc: "2.0", id, method, params });
      child.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
    });

  child.on("exit", (code) => {
    for (const { reject } of pending.values()) reject(new Error(`Mapper exited with ${code}`));
  });

  let buffer = Buffer.alloc(0);
  child.stdout.on("data", (chunk) => {
    buffer = Buffer.concat([buffer, chunk]);
    for (;;) {
      const headerEnd = buffer.indexOf("\r\n\r\n");
      if (headerEnd === -1) return;
      const length = Number(
        /Content-Length: (\d+)/i.exec(buffer.toString("utf8", 0, headerEnd))[1],
      );
      const bodyEnd = headerEnd + 4 + length;
      if (buffer.length < bodyEnd) return;
      const { id, result, error } = JSON.parse(buffer.toString("utf8", headerEnd + 4, bodyEnd));
      buffer = buffer.subarray(bodyEnd);
      const { resolve, reject } = pending.get(id);
      pending.delete(id);
      if (error) reject(new Error(error.message));
      else resolve(result);
    }
  });

  const projectHandle = "example";
  await request("initialize", { positionEncodings: ["utf-16"] });
  await request("openProject", { projectHandle, configFileName, compilerOptions, options: {} });

  return {
    transform: (fileName, content) => request("transform", { projectHandle, fileName, content }),
    stop: () => child.kill(),
  };
}
