import { MessageChannel, Worker } from "node:worker_threads";
import { typeAssertIs } from "./utils/asserts.ts";

type LoadFn = (
  url: string,
  packageName: string | null,
  pluginNameIsAlias: boolean,
  workspaceUri: string | null,
) => Promise<string>;

type SetupFn = (optionsJSON: string) => string | null;

export interface PluginWorkerPool {
  readonly id: number;
  readonly workerCount: number;
  readonly load: LoadFn;
  readonly setup: SetupFn;
  readonly close: () => Promise<void>;
}

interface PendingLoadRequest {
  readonly resolve: (res: string) => void;
  readonly reject: (err: Error) => void;
}

interface ManagedWorker {
  readonly worker: Worker;
  readonly configCh: MessageChannel;
  readonly regCh: MessageChannel;
  readonly pending: Map<number, PendingLoadRequest>;
}

function extractFailureMessage(rawJson: string): string | null {
  try {
    const parsed: unknown = JSON.parse(rawJson);
    if (
      typeof parsed === "object"
      && parsed !== null
      && "Failure" in parsed
      && typeof parsed.Failure === "string"
    ) {
      return parsed.Failure;
    }
  } catch {
    // Ignore malformed JSON
  }
  return null;
}

/**
 * Spawn `workerCount - 1` background `worker_threads` isolates attached to `sessionId`.
 * Called lazily on the first `loadPlugin` request so runs without JS plugins spawn zero workers.
 */
export async function createPluginPool(
  sessionId: number,
  workerCount: number,
  loadMain: LoadFn,
  setupMain: SetupFn,
): Promise<PluginWorkerPool> {
  const workerUrl = new URL("./plugin-thread-worker.js", import.meta.url);
  const workers: ManagedWorker[] = [];
  const readyPromises: Promise<void>[] = [];
  let closing = false;
  let lintingStarted = false;
  let fatalError: string | null = null;

  function rejectAllPending(pending: Map<number, PendingLoadRequest>, err: Error): void {
    for (const entry of pending.values()) {
      entry.reject(err);
    }
    pending.clear();
  }

  async function terminateAll(): Promise<void> {
    closing = true;
    for (const w of workers) {
      w.configCh.port1.close();
      w.regCh.port1.close();
      rejectAllPending(w.pending, new Error("JS plugin worker pool closed"));
    }
    await Promise.all(workers.map((w) => w.worker.terminate()));
  }

  try {
    for (let idx = 1; idx < workerCount; idx++) {
      const configCh = new MessageChannel();
      const regCh = new MessageChannel();
      const pending = new Map<number, PendingLoadRequest>();

      const worker = new Worker(workerUrl, {
        workerData: {
          sessionId,
          workerIndex: idx,
          configPort: configCh.port2,
          regPort: regCh.port2,
        },
        transferList: [configCh.port2, regCh.port2],
      });

      regCh.port1.on("message", (msg: unknown) => {
        typeAssertIs<{ reqId: number; res: string }>(msg);
        const entry = pending.get(msg.reqId);
        if (entry !== undefined) {
          pending.delete(msg.reqId);
          entry.resolve(msg.res);
        }
      });

      let readySettled = false;
      let workerError: Error | null = null;
      readyPromises.push(
        new Promise<void>((resolve, reject) => {
          worker.once("message", () => {
            readySettled = true;
            resolve();
          });
          worker.on("error", (err) => {
            const error = err instanceof Error ? err : new Error(String(err));
            workerError = error;
            fatalError ??= `JS plugin thread worker ${idx} crashed: ${error.message}`;
            if (!readySettled) {
              readySettled = true;
              reject(error);
            }
            rejectAllPending(pending, error);
          });
          worker.on("exit", (code) => {
            if (closing && workerError === null) return;
            const msg =
              workerError !== null
                ? `JS plugin thread worker ${idx} crashed: ${workerError.message}`
                : `JS plugin thread worker ${idx} exited unexpectedly with code ${code}`;
            if (lintingStarted) {
              process.stderr.write(`${msg}\n`);
              process.exit(code !== 0 ? code : 1);
            }
            const error = new Error(msg);
            fatalError ??= msg;
            if (!readySettled) {
              readySettled = true;
              reject(error);
            }
            rejectAllPending(pending, error);
          });
        }),
      );

      workers.push({ worker, configCh, regCh, pending });
    }

    await Promise.all(readyPromises);
  } catch (err) {
    await terminateAll();
    throw err;
  }

  let nextReqId = 1;
  let loadChain = Promise.resolve();

  const load: LoadFn = (url, packageName, pluginNameIsAlias, workspaceUri) => {
    const args: [string, string | null, boolean, string | null] = [
      url,
      packageName,
      pluginNameIsAlias,
      workspaceUri,
    ];
    const p = loadChain.then(async () => {
      if (fatalError !== null) {
        return JSON.stringify({ Failure: fatalError });
      }
      try {
        const reqId = nextReqId++;
        const workerPromises = workers.map(
          (w) =>
            new Promise<string>((resolve, reject) => {
              if (fatalError !== null) {
                reject(new Error(fatalError));
                return;
              }
              w.pending.set(reqId, { resolve, reject });
              w.regCh.port1.postMessage({ reqId, args });
            }),
        );
        const [mainRes, ...workerResults] = await Promise.all([
          loadMain(args[0], args[1], args[2], args[3]),
          ...workerPromises,
        ]);
        for (const wr of workerResults) {
          if (wr !== mainRes) {
            const err =
              extractFailureMessage(mainRes)
              ?? extractFailureMessage(wr)
              ?? `Inconsistent JS plugin registration across workers: ${url}`;
            fatalError ??= err;
            return JSON.stringify({ Failure: err });
          }
        }
        return mainRes;
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        fatalError ??= msg;
        return JSON.stringify({ Failure: msg });
      }
    });
    loadChain = p.then(
      () => {},
      () => {},
    );
    return p;
  };

  return {
    id: sessionId,
    workerCount,
    load,
    setup(optionsJSON: string) {
      if (fatalError !== null) return fatalError;
      const err = setupMain(optionsJSON);
      if (err === null) {
        lintingStarted = true;
        for (const w of workers) {
          w.configCh.port1.postMessage(optionsJSON);
        }
      }
      return err;
    },
    close: terminateAll,
  };
}
