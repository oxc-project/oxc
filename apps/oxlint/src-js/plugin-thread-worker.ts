import { parentPort, receiveMessageOnPort, workerData } from "node:worker_threads";
import { attachPluginThreadWorker } from "./bindings.js";
import { lintFile, loadPlugin, setupRuleConfigs } from "./plugins/index.ts";
import { typeAssertIs } from "./utils/asserts.ts";

import type { MessagePort } from "node:worker_threads";

interface ThreadWorkerData {
  readonly sessionId: number;
  readonly workerIndex: number;
  readonly configPort: MessagePort;
  readonly regPort: MessagePort;
}

interface LoadRequest {
  readonly reqId: number;
  readonly args: [string, string | null, boolean, string | null];
}

const rawData: unknown = workerData;
typeAssertIs<ThreadWorkerData>(rawData);

let hasConfig = false;
let configError: string | null = null;

attachPluginThreadWorker(
  rawData.sessionId,
  rawData.workerIndex,
  (
    filePath,
    bufferId,
    buffer,
    ruleListId,
    ruleIds,
    optionsIds,
    configId,
    settingsJSON,
    globalsJSON,
    collectTimings,
    workspaceUri,
  ) => {
    for (
      let pkt = receiveMessageOnPort(rawData.configPort);
      pkt !== undefined;
      pkt = receiveMessageOnPort(rawData.configPort)
    ) {
      const msg: unknown = pkt.message;
      typeAssertIs<string>(msg);
      configError = setupRuleConfigs(msg);
      hasConfig = true;
    }
    if (!hasConfig || configError !== null) {
      return JSON.stringify({
        Failure: { message: configError ?? "Missing plugin configuration" },
      });
    }
    return lintFile(
      filePath,
      bufferId,
      buffer ?? null,
      ruleListId,
      ruleIds ?? null,
      optionsIds ?? null,
      configId,
      settingsJSON ?? null,
      globalsJSON ?? null,
      collectTimings,
      workspaceUri ?? null,
    );
  },
);

rawData.regPort.on("message", (req: unknown) => {
  typeAssertIs<LoadRequest>(req);
  void loadPlugin(req.args[0], req.args[1], req.args[2], req.args[3]).then((res) => {
    rawData.regPort.postMessage({ reqId: req.reqId, res });
  });
});

parentPort?.postMessage({ ready: true });
