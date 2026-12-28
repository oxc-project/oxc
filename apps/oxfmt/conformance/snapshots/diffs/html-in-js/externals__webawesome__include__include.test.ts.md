# externals/webawesome/include/include.test.ts

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -44,14 +44,16 @@
           expect(el.allowScripts).to.be.false;
         });
 
         it("should set the src property via attribute", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("content"),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("content"),
+            });
 
           const el = await fixture<WaInclude>(
             html`<wa-include src="/test-src"></wa-include>`,
           );
@@ -74,14 +76,16 @@
       });
 
       describe("events", () => {
         it("should emit wa-load when content is successfully loaded", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("<p>Hello</p>"),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("<p>Hello</p>"),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 
@@ -96,14 +100,16 @@
           expect(loadHandler).to.have.been.calledOnce;
         });
 
         it("should emit wa-include-error when content fails to load", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: false,
-            status: 404,
-            text: () => delayResolve(""),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: false,
+              status: 404,
+              text: () => delayResolve(""),
+            });
 
           const errorHandler = sinon.spy();
           document.addEventListener("wa-include-error", errorHandler);
 
@@ -139,15 +145,17 @@
       });
 
       describe("behavior", () => {
         it("should inject loaded HTML into its innerHTML", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () =>
-              delayResolve('<span class="test-content">Loaded</span>'),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () =>
+                delayResolve('<span class="test-content">Loaded</span>'),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 
@@ -169,20 +177,24 @@
             resolveFirst = resolve;
           });
 
           const fetchStub = sinon.stub(window, "fetch");
-          fetchStub.onFirstCall().resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => firstPromise,
-          });
-          fetchStub.onSecondCall().resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("Second content"),
-          });
+          fetchStub
+            .onFirstCall()
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => firstPromise,
+            });
+          fetchStub
+            .onSecondCall()
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("Second content"),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 

`````

### Actual (oxfmt)

`````ts
import { aTimeout, expect, waitUntil } from "@open-wc/testing";
import { html } from "lit";
import sinon from "sinon";
import { fixtures } from "../../internal/test/fixture.js";
import type WaInclude from "./include.js";

const stubbedFetchResponse: Response = {
  headers: new Headers(),
  ok: true,
  redirected: false,
  status: 200,
  statusText: "OK",
  type: "default",
  url: "",
  json: () => Promise.resolve({}),
  text: () => Promise.resolve(""),
  blob: sinon.fake() as unknown as () => Promise<Blob>,
  arrayBuffer: sinon.fake() as unknown as () => Promise<ArrayBuffer>,
  formData: sinon.fake() as unknown as () => Promise<FormData>,
  bodyUsed: false,
  body: null,
  clone: sinon.fake() as unknown as () => Response,
  bytes: sinon.fake() as unknown as () => Promise<Uint8Array<ArrayBuffer>>,
};

async function delayResolve(resolveValue: string) {
  await aTimeout(10);
  return resolveValue;
}

describe("<wa-include>", () => {
  afterEach(() => {
    sinon.verifyAndRestore();
  });

  for (const fixture of fixtures) {
    describe(`with "${fixture.type}" rendering`, () => {
      describe("properties", () => {
        it("should have correct default property values", async () => {
          const el = await fixture<WaInclude>(html`<wa-include></wa-include>`);

          expect(el.src).to.be.undefined;
          expect(el.mode).to.equal("cors");
          expect(el.allowScripts).to.be.false;
        });

        it("should set the src property via attribute", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("content"),
            });

          const el = await fixture<WaInclude>(
            html`<wa-include src="/test-src"></wa-include>`,
          );
          expect(el.src).to.equal("/test-src");
        });

        it("should set the mode property via attribute", async () => {
          const el = await fixture<WaInclude>(
            html`<wa-include mode="same-origin"></wa-include>`,
          );
          expect(el.mode).to.equal("same-origin");
        });

        it("should set the allow-scripts property via attribute", async () => {
          const el = await fixture<WaInclude>(
            html`<wa-include allow-scripts></wa-include>`,
          );
          expect(el.allowScripts).to.be.true;
        });
      });

      describe("events", () => {
        it("should emit wa-load when content is successfully loaded", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("<p>Hello</p>"),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/found"></wa-include>`,
          );

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          expect(el.innerHTML).to.contain("<p>Hello</p>");
          expect(loadHandler).to.have.been.calledOnce;
        });

        it("should emit wa-include-error when content fails to load", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: false,
              status: 404,
              text: () => delayResolve(""),
            });

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(
            html`<wa-include src="/not-found"></wa-include>`,
          );

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", 404);
        });

        it("should emit wa-include-error with status -1 when fetch throws", async () => {
          sinon.stub(window, "fetch").rejects(new Error("Network error"));

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(
            html`<wa-include src="/network-error"></wa-include>`,
          );

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", -1);
        });
      });

      describe("behavior", () => {
        it("should inject loaded HTML into its innerHTML", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () =>
                delayResolve('<span class="test-content">Loaded</span>'),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/content"></wa-include>`,
          );

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          const span = el.querySelector(".test-content");
          expect(span).to.exist;
          expect(span!.textContent).to.equal("Loaded");
        });

        it("should not update innerHTML if src changes before the request completes", async () => {
          let resolveFirst: (value: string) => void;
          const firstPromise = new Promise<string>((resolve) => {
            resolveFirst = resolve;
          });

          const fetchStub = sinon.stub(window, "fetch");
          fetchStub
            .onFirstCall()
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => firstPromise,
            });
          fetchStub
            .onSecondCall()
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("Second content"),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/first"></wa-include>`,
          );

          // Change src before first request completes
          el.src = "/second";
          await el.updateComplete;

          // Now resolve the first request
          resolveFirst!("First content");
          await aTimeout(50);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          // Should contain second content, not first
          expect(el.innerHTML).to.contain("Second content");
        });
      });
    });
  }
});

`````

### Expected (prettier)

`````ts
import { aTimeout, expect, waitUntil } from "@open-wc/testing";
import { html } from "lit";
import sinon from "sinon";
import { fixtures } from "../../internal/test/fixture.js";
import type WaInclude from "./include.js";

const stubbedFetchResponse: Response = {
  headers: new Headers(),
  ok: true,
  redirected: false,
  status: 200,
  statusText: "OK",
  type: "default",
  url: "",
  json: () => Promise.resolve({}),
  text: () => Promise.resolve(""),
  blob: sinon.fake() as unknown as () => Promise<Blob>,
  arrayBuffer: sinon.fake() as unknown as () => Promise<ArrayBuffer>,
  formData: sinon.fake() as unknown as () => Promise<FormData>,
  bodyUsed: false,
  body: null,
  clone: sinon.fake() as unknown as () => Response,
  bytes: sinon.fake() as unknown as () => Promise<Uint8Array<ArrayBuffer>>,
};

async function delayResolve(resolveValue: string) {
  await aTimeout(10);
  return resolveValue;
}

describe("<wa-include>", () => {
  afterEach(() => {
    sinon.verifyAndRestore();
  });

  for (const fixture of fixtures) {
    describe(`with "${fixture.type}" rendering`, () => {
      describe("properties", () => {
        it("should have correct default property values", async () => {
          const el = await fixture<WaInclude>(html`<wa-include></wa-include>`);

          expect(el.src).to.be.undefined;
          expect(el.mode).to.equal("cors");
          expect(el.allowScripts).to.be.false;
        });

        it("should set the src property via attribute", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("content"),
          });

          const el = await fixture<WaInclude>(
            html`<wa-include src="/test-src"></wa-include>`,
          );
          expect(el.src).to.equal("/test-src");
        });

        it("should set the mode property via attribute", async () => {
          const el = await fixture<WaInclude>(
            html`<wa-include mode="same-origin"></wa-include>`,
          );
          expect(el.mode).to.equal("same-origin");
        });

        it("should set the allow-scripts property via attribute", async () => {
          const el = await fixture<WaInclude>(
            html`<wa-include allow-scripts></wa-include>`,
          );
          expect(el.allowScripts).to.be.true;
        });
      });

      describe("events", () => {
        it("should emit wa-load when content is successfully loaded", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("<p>Hello</p>"),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/found"></wa-include>`,
          );

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          expect(el.innerHTML).to.contain("<p>Hello</p>");
          expect(loadHandler).to.have.been.calledOnce;
        });

        it("should emit wa-include-error when content fails to load", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: false,
            status: 404,
            text: () => delayResolve(""),
          });

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(
            html`<wa-include src="/not-found"></wa-include>`,
          );

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", 404);
        });

        it("should emit wa-include-error with status -1 when fetch throws", async () => {
          sinon.stub(window, "fetch").rejects(new Error("Network error"));

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(
            html`<wa-include src="/network-error"></wa-include>`,
          );

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", -1);
        });
      });

      describe("behavior", () => {
        it("should inject loaded HTML into its innerHTML", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () =>
              delayResolve('<span class="test-content">Loaded</span>'),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/content"></wa-include>`,
          );

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          const span = el.querySelector(".test-content");
          expect(span).to.exist;
          expect(span!.textContent).to.equal("Loaded");
        });

        it("should not update innerHTML if src changes before the request completes", async () => {
          let resolveFirst: (value: string) => void;
          const firstPromise = new Promise<string>((resolve) => {
            resolveFirst = resolve;
          });

          const fetchStub = sinon.stub(window, "fetch");
          fetchStub.onFirstCall().resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => firstPromise,
          });
          fetchStub.onSecondCall().resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("Second content"),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(
            html`<wa-include src="/first"></wa-include>`,
          );

          // Change src before first request completes
          el.src = "/second";
          await el.updateComplete;

          // Now resolve the first request
          resolveFirst!("First content");
          await aTimeout(50);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          // Should contain second content, not first
          expect(el.innerHTML).to.contain("Second content");
        });
      });
    });
  }
});

`````

## Option 2

`````json
{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -46,14 +46,16 @@
           expect(el.allowScripts).to.be.false;
         });
 
         it("should set the src property via attribute", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("content"),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("content"),
+            });
 
           const el = await fixture<WaInclude>(html`
             <wa-include src="/test-src"></wa-include>
           `);
@@ -76,14 +78,16 @@
       });
 
       describe("events", () => {
         it("should emit wa-load when content is successfully loaded", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("<p>Hello</p>"),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("<p>Hello</p>"),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 
@@ -98,14 +102,16 @@
           expect(loadHandler).to.have.been.calledOnce;
         });
 
         it("should emit wa-include-error when content fails to load", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: false,
-            status: 404,
-            text: () => delayResolve(""),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: false,
+              status: 404,
+              text: () => delayResolve(""),
+            });
 
           const errorHandler = sinon.spy();
           document.addEventListener("wa-include-error", errorHandler);
 
@@ -141,14 +147,16 @@
       });
 
       describe("behavior", () => {
         it("should inject loaded HTML into its innerHTML", async () => {
-          sinon.stub(window, "fetch").resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve('<span class="test-content">Loaded</span>'),
-          });
+          sinon
+            .stub(window, "fetch")
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve('<span class="test-content">Loaded</span>'),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 
@@ -170,20 +178,24 @@
             resolveFirst = resolve;
           });
 
           const fetchStub = sinon.stub(window, "fetch");
-          fetchStub.onFirstCall().resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => firstPromise,
-          });
-          fetchStub.onSecondCall().resolves({
-            ...stubbedFetchResponse,
-            ok: true,
-            status: 200,
-            text: () => delayResolve("Second content"),
-          });
+          fetchStub
+            .onFirstCall()
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => firstPromise,
+            });
+          fetchStub
+            .onSecondCall()
+            .resolves({
+              ...stubbedFetchResponse,
+              ok: true,
+              status: 200,
+              text: () => delayResolve("Second content"),
+            });
 
           const loadHandler = sinon.spy();
           document.addEventListener("wa-load", loadHandler);
 

`````

### Actual (oxfmt)

`````ts
import { aTimeout, expect, waitUntil } from "@open-wc/testing";
import { html } from "lit";
import sinon from "sinon";
import { fixtures } from "../../internal/test/fixture.js";
import type WaInclude from "./include.js";

const stubbedFetchResponse: Response = {
  headers: new Headers(),
  ok: true,
  redirected: false,
  status: 200,
  statusText: "OK",
  type: "default",
  url: "",
  json: () => Promise.resolve({}),
  text: () => Promise.resolve(""),
  blob: sinon.fake() as unknown as () => Promise<Blob>,
  arrayBuffer: sinon.fake() as unknown as () => Promise<ArrayBuffer>,
  formData: sinon.fake() as unknown as () => Promise<FormData>,
  bodyUsed: false,
  body: null,
  clone: sinon.fake() as unknown as () => Response,
  bytes: sinon.fake() as unknown as () => Promise<Uint8Array<ArrayBuffer>>,
};

async function delayResolve(resolveValue: string) {
  await aTimeout(10);
  return resolveValue;
}

describe("<wa-include>", () => {
  afterEach(() => {
    sinon.verifyAndRestore();
  });

  for (const fixture of fixtures) {
    describe(`with "${fixture.type}" rendering`, () => {
      describe("properties", () => {
        it("should have correct default property values", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include></wa-include>
          `);

          expect(el.src).to.be.undefined;
          expect(el.mode).to.equal("cors");
          expect(el.allowScripts).to.be.false;
        });

        it("should set the src property via attribute", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("content"),
            });

          const el = await fixture<WaInclude>(html`
            <wa-include src="/test-src"></wa-include>
          `);
          expect(el.src).to.equal("/test-src");
        });

        it("should set the mode property via attribute", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include mode="same-origin"></wa-include>
          `);
          expect(el.mode).to.equal("same-origin");
        });

        it("should set the allow-scripts property via attribute", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include allow-scripts></wa-include>
          `);
          expect(el.allowScripts).to.be.true;
        });
      });

      describe("events", () => {
        it("should emit wa-load when content is successfully loaded", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("<p>Hello</p>"),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/found"></wa-include>
          `);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          expect(el.innerHTML).to.contain("<p>Hello</p>");
          expect(loadHandler).to.have.been.calledOnce;
        });

        it("should emit wa-include-error when content fails to load", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: false,
              status: 404,
              text: () => delayResolve(""),
            });

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(html`
            <wa-include src="/not-found"></wa-include>
          `);

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", 404);
        });

        it("should emit wa-include-error with status -1 when fetch throws", async () => {
          sinon.stub(window, "fetch").rejects(new Error("Network error"));

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(html`
            <wa-include src="/network-error"></wa-include>
          `);

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", -1);
        });
      });

      describe("behavior", () => {
        it("should inject loaded HTML into its innerHTML", async () => {
          sinon
            .stub(window, "fetch")
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve('<span class="test-content">Loaded</span>'),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/content"></wa-include>
          `);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          const span = el.querySelector(".test-content");
          expect(span).to.exist;
          expect(span!.textContent).to.equal("Loaded");
        });

        it("should not update innerHTML if src changes before the request completes", async () => {
          let resolveFirst: (value: string) => void;
          const firstPromise = new Promise<string>((resolve) => {
            resolveFirst = resolve;
          });

          const fetchStub = sinon.stub(window, "fetch");
          fetchStub
            .onFirstCall()
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => firstPromise,
            });
          fetchStub
            .onSecondCall()
            .resolves({
              ...stubbedFetchResponse,
              ok: true,
              status: 200,
              text: () => delayResolve("Second content"),
            });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/first"></wa-include>
          `);

          // Change src before first request completes
          el.src = "/second";
          await el.updateComplete;

          // Now resolve the first request
          resolveFirst!("First content");
          await aTimeout(50);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          // Should contain second content, not first
          expect(el.innerHTML).to.contain("Second content");
        });
      });
    });
  }
});

`````

### Expected (prettier)

`````ts
import { aTimeout, expect, waitUntil } from "@open-wc/testing";
import { html } from "lit";
import sinon from "sinon";
import { fixtures } from "../../internal/test/fixture.js";
import type WaInclude from "./include.js";

const stubbedFetchResponse: Response = {
  headers: new Headers(),
  ok: true,
  redirected: false,
  status: 200,
  statusText: "OK",
  type: "default",
  url: "",
  json: () => Promise.resolve({}),
  text: () => Promise.resolve(""),
  blob: sinon.fake() as unknown as () => Promise<Blob>,
  arrayBuffer: sinon.fake() as unknown as () => Promise<ArrayBuffer>,
  formData: sinon.fake() as unknown as () => Promise<FormData>,
  bodyUsed: false,
  body: null,
  clone: sinon.fake() as unknown as () => Response,
  bytes: sinon.fake() as unknown as () => Promise<Uint8Array<ArrayBuffer>>,
};

async function delayResolve(resolveValue: string) {
  await aTimeout(10);
  return resolveValue;
}

describe("<wa-include>", () => {
  afterEach(() => {
    sinon.verifyAndRestore();
  });

  for (const fixture of fixtures) {
    describe(`with "${fixture.type}" rendering`, () => {
      describe("properties", () => {
        it("should have correct default property values", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include></wa-include>
          `);

          expect(el.src).to.be.undefined;
          expect(el.mode).to.equal("cors");
          expect(el.allowScripts).to.be.false;
        });

        it("should set the src property via attribute", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("content"),
          });

          const el = await fixture<WaInclude>(html`
            <wa-include src="/test-src"></wa-include>
          `);
          expect(el.src).to.equal("/test-src");
        });

        it("should set the mode property via attribute", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include mode="same-origin"></wa-include>
          `);
          expect(el.mode).to.equal("same-origin");
        });

        it("should set the allow-scripts property via attribute", async () => {
          const el = await fixture<WaInclude>(html`
            <wa-include allow-scripts></wa-include>
          `);
          expect(el.allowScripts).to.be.true;
        });
      });

      describe("events", () => {
        it("should emit wa-load when content is successfully loaded", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("<p>Hello</p>"),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/found"></wa-include>
          `);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          expect(el.innerHTML).to.contain("<p>Hello</p>");
          expect(loadHandler).to.have.been.calledOnce;
        });

        it("should emit wa-include-error when content fails to load", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: false,
            status: 404,
            text: () => delayResolve(""),
          });

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(html`
            <wa-include src="/not-found"></wa-include>
          `);

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", 404);
        });

        it("should emit wa-include-error with status -1 when fetch throws", async () => {
          sinon.stub(window, "fetch").rejects(new Error("Network error"));

          const errorHandler = sinon.spy();
          document.addEventListener("wa-include-error", errorHandler);

          await fixture<WaInclude>(html`
            <wa-include src="/network-error"></wa-include>
          `);

          await waitUntil(() => errorHandler.calledOnce);
          document.removeEventListener("wa-include-error", errorHandler);

          expect(errorHandler).to.have.been.calledOnce;
          const event = errorHandler.firstCall.args[0] as CustomEvent;
          expect(event.detail).to.have.property("status", -1);
        });
      });

      describe("behavior", () => {
        it("should inject loaded HTML into its innerHTML", async () => {
          sinon.stub(window, "fetch").resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve('<span class="test-content">Loaded</span>'),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/content"></wa-include>
          `);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          const span = el.querySelector(".test-content");
          expect(span).to.exist;
          expect(span!.textContent).to.equal("Loaded");
        });

        it("should not update innerHTML if src changes before the request completes", async () => {
          let resolveFirst: (value: string) => void;
          const firstPromise = new Promise<string>((resolve) => {
            resolveFirst = resolve;
          });

          const fetchStub = sinon.stub(window, "fetch");
          fetchStub.onFirstCall().resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => firstPromise,
          });
          fetchStub.onSecondCall().resolves({
            ...stubbedFetchResponse,
            ok: true,
            status: 200,
            text: () => delayResolve("Second content"),
          });

          const loadHandler = sinon.spy();
          document.addEventListener("wa-load", loadHandler);

          const el = await fixture<WaInclude>(html`
            <wa-include src="/first"></wa-include>
          `);

          // Change src before first request completes
          el.src = "/second";
          await el.updateComplete;

          // Now resolve the first request
          resolveFirst!("First content");
          await aTimeout(50);

          await waitUntil(() => loadHandler.calledOnce);
          document.removeEventListener("wa-load", loadHandler);

          // Should contain second content, not first
          expect(el.innerHTML).to.contain("Second content");
        });
      });
    });
  }
});

`````
