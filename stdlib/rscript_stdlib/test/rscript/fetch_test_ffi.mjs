// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import { createServer } from "node:http";

// Starts a server on a free port and resolves with the port. The server is
// unref'd so it doesn't keep the test run alive.
export function start_server() {
  const server = createServer((request, response) => {
    const chunks = [];
    request.on("data", (chunk) => chunks.push(chunk));
    request.on("end", () => {
      const body = Buffer.concat(chunks);
      switch (request.url) {
        case "/text":
          response.writeHead(200, { "content-type": "text/plain" });
          return response.end("hello");
        case "/json":
          response.writeHead(200, { "content-type": "application/json" });
          return response.end('{"name":"rscript","n":1}');
        case "/bad-json":
          response.writeHead(200);
          return response.end("{nope");
        case "/bytes":
          response.writeHead(200);
          return response.end(Buffer.from([0, 1, 2, 255]));
        case "/echo":
          response.writeHead(201, {
            "x-method": request.method,
            "x-wibble": request.headers["x-wibble"] ?? "",
          });
          return response.end(body);
        default:
          response.writeHead(404);
          return response.end("not found");
      }
    });
  });
  return new Promise((resolve) => {
    server.listen(0, "127.0.0.1", () => {
      server.unref();
      resolve(server.address().port);
    });
  });
}
