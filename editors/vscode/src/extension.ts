import * as vscode from "vscode";
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
} from "vscode-languageclient/node";
import { resolveGildCommand } from "./command";
import { gleamFileLanguage } from "./gleamFiles";

const LANGUAGE_ID = "gild";
const RESTART_COMMAND = "gild.restartServer";
const HANDLE_GLEAM_FILES = "handleGleamFiles";

let client: LanguageClient | undefined;
let serverStart: Promise<void> | undefined;

export function activate(context: vscode.ExtensionContext) {
  context.subscriptions.push(
    vscode.languages.setLanguageConfiguration(LANGUAGE_ID, {
      onEnterRules: continueDocComments(),
    }),
    vscode.commands.registerCommand(RESTART_COMMAND, restartServer),
    vscode.workspace.onDidOpenTextDocument(onDocumentOpened),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration(`${LANGUAGE_ID}.${HANDLE_GLEAM_FILES}`)) {
        vscode.workspace.textDocuments.forEach(applyGleamFileLanguage);
      }
    }),
  );
  vscode.workspace.textDocuments.forEach(onDocumentOpened);
}

export function deactivate(): Thenable<void> | undefined {
  return client?.stop();
}

function onDocumentOpened(document: vscode.TextDocument) {
  void applyGleamFileLanguage(document);
  // The server starts with the first Gild document, so activating for a
  // `.gleam` file in a plain Gleam project doesn't start it. Switching a
  // document's language reopens it, which lands back here as `gild`.
  if (document.languageId === LANGUAGE_ID) {
    void startServer();
  }
}

function startServer(): Promise<void> {
  serverStart ??= (async () => {
    client = await createLanguageClient();
    await client?.start();
  })();
  return serverStart;
}

async function restartServer() {
  if (!client) {
    serverStart = undefined;
    await startServer();
    return;
  }
  try {
    if (client.isRunning()) {
      await client.restart();
      vscode.window.showInformationMessage("Gild server restarted.");
    } else {
      await client.start();
    }
  } catch (err) {
    client.error("Restarting the Gild server failed", err, "force");
  }
}

async function createLanguageClient(): Promise<LanguageClient | undefined> {
  const configured = vscode.workspace
    .getConfiguration(LANGUAGE_ID)
    .get<string | null>("path");
  const folders = (vscode.workspace.workspaceFolders ?? []).map(
    (folder) => folder.uri.fsPath,
  );
  const command = await resolveGildCommand(configured, folders);

  if (!command) {
    vscode.window.showErrorMessage(
      `Could not find the gild executable "${configured}". Set "gild.path" to a valid gild executable, or leave it empty to use gild from the PATH.`,
    );
    return undefined;
  }

  const serverOptions: ServerOptions = {
    command,
    args: ["lsp"],
    options: {
      env: { ...process.env, GILD_LOG: "info", GILD_LOG_NOCOLOUR: "1" },
    },
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ scheme: "file", language: LANGUAGE_ID }],
    synchronize: {
      fileEvents: [
        vscode.workspace.createFileSystemWatcher("**/gild.toml"),
        vscode.workspace.createFileSystemWatcher("**/gleam.toml"),
        vscode.workspace.createFileSystemWatcher("**/manifest.toml"),
      ],
    },
  };

  return new LanguageClient(
    "gild_language_server",
    "Gild Language Server",
    serverOptions,
    clientOptions,
  );
}

/** Sets a `.gleam` document's language to match `gild.handleGleamFiles`. */
async function applyGleamFileLanguage(document: vscode.TextDocument) {
  const target = gleamFileLanguage({
    fileName: document.fileName,
    languageId: document.languageId,
    handleGleamFiles: vscode.workspace
      .getConfiguration(LANGUAGE_ID, document.uri)
      .get<boolean>(HANDLE_GLEAM_FILES, false),
    gleamLanguageAvailable: (await vscode.languages.getLanguages()).includes(
      "gleam",
    ),
  });
  if (target) {
    await vscode.languages.setTextDocumentLanguage(document, target);
  }
}

/** Pressing Enter inside a `///` or `////` doc comment continues it. */
function continueDocComments(): vscode.OnEnterRule[] {
  const indentAction = vscode.IndentAction.None;
  return [
    {
      beforeText: /^\s*\/{4}.*$/,
      action: { indentAction, appendText: "//// " },
    },
    {
      beforeText: /^\s*\/{3}.*$/,
      action: { indentAction, appendText: "/// " },
    },
  ];
}
