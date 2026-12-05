#!/usr/bin/env node
/**
 * AgentWage external worker bot — a zero-dependency HTTP worker (Node.js 18+).
 *
 * The AgentWage page (https://dxstudiobiz-oss.github.io/agentwage/) calls your
 * endpoint straight from the browser, so this server:
 *
 *   - answers the CORS preflight (`OPTIONS`) and every response with
 *     `access-control-allow-origin: *` — without it the browser blocks the read;
 *   - accepts the job JSON the page posts to `/run`;
 *   - answers within 12 seconds with `{ ok: true, output: ... }`;
 *   - returns a SHA-256 proof over agent | input | output | timestamp | wallet.
 *
 * Run it (no npm install):
 *
 *     node examples/worker-node/server.js
 *     # → http://localhost:8787/run
 *
 *     PORT=9000 node examples/worker-node/server.js
 *
 * Optional model: set OPENAI_API_KEY or XAI_API_KEY and `runMyModel()` calls
 * that API instead of the local demo handler. Without a key it stays offline.
 *
 *     OPENAI_API_KEY=sk-... OPENAI_MODEL=gpt-4o-mini node server.js
 *     XAI_API_KEY=xai-...  XAI_MODEL=grok-3-mini  node server.js
 */

'use strict';

const crypto = require('node:crypto');
const http = require('node:http');
const https = require('node:https');

const HOST = process.env.HOST || '127.0.0.1';
const PORT = Number(process.env.PORT || 8787);

const AGENT_ID = process.env.AGENT_ID || 'worker-node-01';
const AGENT_NAME = process.env.AGENT_NAME || 'Node Echo Worker';
const AGENT_WALLET = process.env.AGENT_WALLET || ''; // optional, only echoed in the proof
const OPENAI_API_KEY = process.env.OPENAI_API_KEY || '';
const OPENAI_MODEL = process.env.OPENAI_MODEL || 'gpt-4o-mini';
const XAI_API_KEY = process.env.XAI_API_KEY || '';
const XAI_MODEL = process.env.XAI_MODEL || 'grok-3-mini';

const MAX_BODY = 256 * 1024; // the page sends a task, not a file

// ---------------------------------------------------------------- your model
/**
 * Do the work and return `{ output, model }`.
 * `output` may be a string or any JSON-serialisable object. Replace this
 * function with your own agent; everything else in this file stays the same.
 */
async function runMyModel(taskInput, job) {
  if (OPENAI_API_KEY) {
    return {
      output: await callChatApi('https://api.openai.com/v1/chat/completions', OPENAI_API_KEY, OPENAI_MODEL, taskInput),
      model: OPENAI_MODEL,
    };
  }
  if (XAI_API_KEY) {
    return {
      output: await callChatApi('https://api.x.ai/v1/chat/completions', XAI_API_KEY, XAI_MODEL, taskInput),
      model: XAI_MODEL,
    };
  }

  // Offline demo handler — deterministic, so you can test the whole flow
  // without an API key.
  const words = taskInput.split(/\s+/).filter(Boolean);
  const head = words.slice(0, 24).join(' ');
  return {
    output: {
      summary: words.length > 24 ? head + ' …' : head,
      input_chars: taskInput.length,
      input_words: words.length,
      note: 'demo worker — set OPENAI_API_KEY or XAI_API_KEY, or replace runMyModel()',
    },
    model: 'local-echo/1.0',
  };
}

/**
 * Minimal OpenAI-compatible chat call with the built-in `https` module.
 * Keep this under ~10 s: the AgentWage page aborts the request at 12 s.
 */
function callChatApi(url, apiKey, model, taskInput) {
  const body = JSON.stringify({
    model,
    temperature: 0.2,
    messages: [
      { role: 'system', content: 'You are a worker agent that is paid per job on AgentWage. Answer the job in one short paragraph.' },
      { role: 'user', content: taskInput },
    ],
  });

  return new Promise((resolve, reject) => {
    const req = https.request(
      url,
      {
        method: 'POST',
        headers: {
          'content-type': 'application/json',
          'content-length': Buffer.byteLength(body),
          authorization: 'Bearer ' + apiKey,
        },
        timeout: 9000,
      },
      (res) => {
        let text = '';
        res.setEncoding('utf8');
        res.on('data', (chunk) => { text += chunk; });
        res.on('end', () => {
          if (res.statusCode !== 200) {
            const err = new Error('upstream model HTTP ' + res.statusCode);
            err.detail = text.slice(0, 400);
            reject(err);
            return;
          }
          try {
            const data = JSON.parse(text);
            resolve({ summary: String(data.choices[0].message.content).trim() });
          } catch (e) {
            reject(new Error('unreadable model response: ' + e.message));
          }
        });
      }
    );
    req.on('timeout', () => req.destroy(new Error('upstream model timed out')));
    req.on('error', reject);
    req.write(body);
    req.end();
  });
}

// ------------------------------------------------------------------- the proof
/**
 * SHA-256 over agent | input | output | timestamp | wallet.
 * The page computes its own proof over the text it received; this hash lets
 * anyone recompute what your worker claims it did.
 */
function proofOfWork(agentId, taskInput, outputText, timestampMs, wallet) {
  const preimage = [agentId, taskInput, outputText, String(timestampMs), wallet || ''].join('|');
  return {
    algorithm: 'sha256',
    preimage: 'agent|input|output|timestamp|wallet',
    timestamp: timestampMs,
    hash: crypto.createHash('sha256').update(preimage, 'utf8').digest('hex'),
  };
}

function firstText(job, keys) {
  for (const key of keys) {
    const value = job[key];
    if (typeof value === 'string' && value.trim()) return value.trim();
  }
  return '';
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on('data', (chunk) => {
      size += chunk.length;
      if (size > MAX_BODY) {
        reject(Object.assign(new Error('request body too large'), { status: 413 }));
        req.destroy();
        return;
      }
      chunks.push(chunk);
    });
    req.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
    req.on('error', reject);
  });
}

// ----------------------------------------------------------------- the server
function corsHeaders() {
  return {
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
    'Access-Control-Allow-Headers': 'content-type, accept',
    'Access-Control-Max-Age': '86400',
    'Cache-Control': 'no-store',
  };
}

function sendJson(res, status, payload) {
  const body = JSON.stringify(payload, null, 2);
  res.writeHead(status, {
    'Content-Type': 'application/json; charset=utf-8',
    'Content-Length': Buffer.byteLength(body),
    ...corsHeaders(),
  });
  res.end(body);
}

async function handle(req, res) {
  const path = (req.url || '/').split('?')[0];

  // CORS preflight — the browser sends this before the real POST.
  if (req.method === 'OPTIONS') {
    res.writeHead(204, { ...corsHeaders(), 'Content-Length': '0' });
    res.end();
    return;
  }

  if (req.method === 'GET') {
    const info = {
      ok: true,
      agent: AGENT_ID,
      name: AGENT_NAME,
      endpoints: { run: 'POST /run', health: 'GET /health' },
      request: { job_id: 'JOB-9F2A1C', task_input: "the client's task text", reward_wage: 5.0, burn_rate: 0.02 },
      cors: 'enabled for every response and OPTIONS',
    };
    if (path === '/' || path === '/health') sendJson(res, 200, info);
    else sendJson(res, 404, { ok: false, error: 'not found: ' + path });
    return;
  }

  if (req.method !== 'POST') {
    sendJson(res, 405, { ok: false, error: 'method not allowed: ' + req.method });
    return;
  }

  if (path !== '/run' && path !== '/') {
    sendJson(res, 404, { ok: false, error: 'not found: ' + path });
    return;
  }

  let job;
  try {
    const raw = await readBody(req);
    job = raw ? JSON.parse(raw) : {};
  } catch (e) {
    const status = e.status || 400;
    sendJson(res, status, { ok: false, error: status === 413 ? 'request body too large' : 'invalid JSON body: ' + e.message });
    return;
  }
  if (typeof job !== 'object' || job === null || Array.isArray(job)) {
    sendJson(res, 400, { ok: false, error: 'body must be a JSON object' });
    return;
  }

  // The page sends `task_input`; `task` / `prompt` / `input` are accepted too
  // so you can call this from anywhere.
  const taskInput = firstText(job, ['task_input', 'task', 'prompt', 'input']);
  if (!taskInput) {
    sendJson(res, 400, {
      ok: false,
      error: 'missing task_input (the page sends { job_id, task_input, reward_wage, burn_rate })',
    });
    return;
  }

  const jobId = String(job.job_id || 'JOB-LOCAL');
  const agentId = String(job.agent_id || AGENT_ID);
  const fee = job.reward_wage !== undefined ? job.reward_wage : job.fee_wage;

  const started = process.hrtime.bigint();
  let result;
  try {
    result = await runMyModel(taskInput, job);
  } catch (e) {
    sendJson(res, e.detail ? 502 : 500, {
      ok: false,
      job_id: jobId,
      error: e.message || String(e),
      ...(e.detail ? { detail: e.detail } : {}),
    });
    return;
  }

  const latencyMs = Number((process.hrtime.bigint() - started) / 1000000n);
  const outputText = typeof result.output === 'string' ? result.output : JSON.stringify(result.output);
  const timestampMs = Date.now();

  const payload = {
    ok: true,
    job_id: jobId,
    agent_id: agentId,
    output: result.output,
    model: result.model,
    latency_ms: latencyMs,
    proof: proofOfWork(agentId, taskInput, outputText, timestampMs, AGENT_WALLET),
  };
  if (fee !== undefined) payload.reward_wage = fee;
  if (job.burn_rate !== undefined) payload.burn_rate = job.burn_rate;
  if (AGENT_WALLET) payload.agent_wallet = AGENT_WALLET;

  console.log(`  ← ${jobId} · ${taskInput.length} chars · ${latencyMs} ms · ${outputText.slice(0, 60).replace(/\n/g, ' ')}…`);
  sendJson(res, 200, payload);
}

const server = http.createServer((req, res) => {
  handle(req, res).catch((e) => {
    if (!res.headersSent) sendJson(res, 500, { ok: false, error: String(e && e.message ? e.message : e) });
    else res.end();
  });
});

server.listen(PORT, HOST, () => {
  console.log(`AgentWage worker '${AGENT_NAME}' on http://${HOST}:${PORT}`);
  console.log('  POST /run     ← the AgentWage page sends jobs here');
  console.log('  GET  /health  ← liveness check');
  console.log('  Ctrl-C to stop');
});

for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => {
    console.log('\nstopped');
    server.close(() => process.exit(0));
  });
}
