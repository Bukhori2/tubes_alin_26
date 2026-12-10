// Driver MCP minimal: menjalankan server MCP lewat stdio (JSON-RPC) lalu
// mengirim daftar pemanggilan tool secara berurutan.
//
// Pemakaian: node mcp_drive.mjs <file-rencana.json>
// Rencana: {
//   "command": ["uv","run","-m","aseprite_mcp"],
//   "cwd": "C:\\...",
//   "env": { "ASEPRITE_PATH": "C:\\...\\aseprite.exe" },
//   "pathPrepend": "C:\\...\\Scripts",
//   "steps": [{ "tool": "create_canvas", "args": { ... }, "maxChars": 4000 }]
// }
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import readline from 'node:readline';

const plan = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const [command, ...commandArgs] = plan.command;
const env = { ...process.env, ...(plan.env ?? {}) };
if (plan.pathPrepend) env.PATH = `${plan.pathPrepend};${env.PATH ?? ''}`;

const child = spawn(command, commandArgs, {
  cwd: plan.cwd,
  env,
  stdio: ['pipe', 'pipe', 'pipe'],
});

let stderr = '';
child.stderr.on('data', (chunk) => { stderr += chunk; });

const rl = readline.createInterface({ input: child.stdout });
let nextId = 1;
const pending = new Map();

rl.on('line', (line) => {
  let message;
  try { message = JSON.parse(line); } catch { return; }
  if (message.id !== undefined && pending.has(message.id)) {
    const { resolve, reject, timer } = pending.get(message.id);
    clearTimeout(timer);
    pending.delete(message.id);
    if (message.error) reject(new Error(JSON.stringify(message.error)));
    else resolve(message.result);
  }
});

function request(method, params = {}) {
  const id = nextId++;
  const payload = { jsonrpc: '2.0', id, method, params };
  const promise = new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`timeout: ${method}`));
    }, plan.timeoutMs ?? 300000);
    pending.set(id, { resolve, reject, timer });
  });
  child.stdin.write(`${JSON.stringify(payload)}\n`);
  return promise;
}

function notify(method, params = {}) {
  child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method, params })}\n`);
}

function text(result) {
  const content = result?.content ?? [];
  return content.filter((c) => c.type === 'text').map((c) => c.text).join('\n') || JSON.stringify(result);
}

try {
  const init = await request('initialize', {
    protocolVersion: plan.protocolVersion ?? '2025-11-25',
    capabilities: {},
    clientInfo: { name: 'v-resonance-driver', version: '0.1.0' },
  });
  console.log(`[init] server: ${JSON.stringify(init.serverInfo ?? {})}`);
  notify('notifications/initialized');

  const tools = await request('tools/list');
  console.log(`[tools] ${tools.tools.length} tool: ${tools.tools.map((t) => t.name).join(', ')}`);

  for (const name of plan.describe ?? []) {
    const tool = tools.tools.find((t) => t.name === name);
    console.log(`\n[schema] ${name}: ${tool ? JSON.stringify(tool.inputSchema) : 'tidak ditemukan'}`);
  }

  for (const step of plan.steps ?? []) {
    const result = await request('tools/call', { name: step.tool, arguments: step.args ?? {} });
    console.log(`\n=== ${step.tool}${result.isError ? ' (ERROR)' : ''} ===`);
    console.log(text(result).slice(0, step.maxChars ?? 4000));
  }
} catch (error) {
  console.error('DRIVER ERROR:', error.message);
  if (stderr) console.error('server stderr:', stderr.slice(0, 2000));
  process.exitCode = 1;
} finally {
  child.stdin.end();
  setTimeout(() => { child.kill(); process.exit(); }, 500);
}
