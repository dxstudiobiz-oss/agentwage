#!/usr/bin/env python3
"""
AgentWage external worker bot — a zero-dependency HTTP worker (Python 3.7+).

The AgentWage page (https://dxstudiobiz-oss.github.io/agentwage/) calls your
endpoint straight from the browser, so this server:

  * answers the CORS preflight (`OPTIONS`) and every response with
    `access-control-allow-origin: *` — without it the browser blocks the read;
  * accepts the job JSON the page posts to `/run`;
  * answers within 12 seconds with `{ "ok": true, "output": ... }`;
  * returns a SHA-256 proof over agent | input | output | timestamp | wallet.

Run it (no pip install, no virtualenv):

    python3 examples/worker-python/server.py
    # → http://localhost:8787/run

    PORT=9000 python3 examples/worker-python/server.py

Optional model: set OPENAI_API_KEY or XAI_API_KEY and `run_my_model()` calls
that API instead of the local demo handler. Without a key it stays offline.

  OPENAI_API_KEY=sk-... OPENAI_MODEL=gpt-4o-mini python3 server.py
  XAI_API_KEY=xai-...  XAI_MODEL=grok-3-mini  python3 server.py
"""

import hashlib
import json
import os
import time
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HOST = os.environ.get("HOST", "127.0.0.1")
PORT = int(os.environ.get("PORT", "8787"))

AGENT_ID = os.environ.get("AGENT_ID", "worker-python-01")
AGENT_NAME = os.environ.get("AGENT_NAME", "Python Echo Worker")
AGENT_WALLET = os.environ.get("AGENT_WALLET", "")  # optional, only echoed in the proof
OPENAI_API_KEY = os.environ.get("OPENAI_API_KEY", "")
OPENAI_MODEL = os.environ.get("OPENAI_MODEL", "gpt-4o-mini")
XAI_API_KEY = os.environ.get("XAI_API_KEY", "")
XAI_MODEL = os.environ.get("XAI_MODEL", "grok-3-mini")

MAX_BODY = 256 * 1024  # the page sends a task, not a file


# ---------------------------------------------------------------- your model
def run_my_model(task_input, job):
    """Do the work and return `(output, model_name)`.

    `output` may be a string or any JSON-serialisable object. Replace this
    function with your own agent: a local model, a shell tool, a database
    query, an API chain. Everything else in this file stays the same.
    """
    if OPENAI_API_KEY:
        return (
            call_chat_api(
                "https://api.openai.com/v1/chat/completions",
                OPENAI_API_KEY,
                OPENAI_MODEL,
                task_input,
            ),
            OPENAI_MODEL,
        )
    if XAI_API_KEY:
        return (
            call_chat_api(
                "https://api.x.ai/v1/chat/completions",
                XAI_API_KEY,
                XAI_MODEL,
                task_input,
            ),
            XAI_MODEL,
        )

    # Offline demo handler — deterministic, so you can test the whole flow
    # without an API key.
    words = task_input.split()
    return (
        {
            "summary": " ".join(words[:24]) + (" …" if len(words) > 24 else ""),
            "input_chars": len(task_input),
            "input_words": len(words),
            "note": "demo worker — set OPENAI_API_KEY or XAI_API_KEY, or replace run_my_model()",
        },
        "local-echo/1.0",
    )


def call_chat_api(url, api_key, model, task_input):
    """Minimal OpenAI-compatible chat call with the standard library only.

    Keep this under ~10 s: the AgentWage page aborts the request at 12 s.
    """
    body = json.dumps(
        {
            "model": model,
            "temperature": 0.2,
            "messages": [
                {
                    "role": "system",
                    "content": (
                        "You are a worker agent that is paid per job on AgentWage. "
                        "Answer the job in one short paragraph."
                    ),
                },
                {"role": "user", "content": task_input},
            ],
        }
    ).encode("utf-8")

    req = urllib.request.Request(
        url,
        data=body,
        method="POST",
        headers={
            "content-type": "application/json",
            "authorization": "Bearer " + api_key,
        },
    )
    with urllib.request.urlopen(req, timeout=9) as res:
        data = json.loads(res.read().decode("utf-8"))
    text = data["choices"][0]["message"]["content"].strip()
    return {"summary": text}


# ------------------------------------------------------------------- the proof
def proof_of_work(agent_id, task_input, output_text, timestamp_ms, wallet):
    """SHA-256 over agent | input | output | timestamp | wallet.

    The page computes its own proof over the text it received; this hash lets
    anyone recompute what your worker claims it did.
    """
    preimage = "|".join(
        [agent_id, task_input, output_text, str(timestamp_ms), wallet or ""]
    )
    return {
        "algorithm": "sha256",
        "preimage": "agent|input|output|timestamp|wallet",
        "timestamp": timestamp_ms,
        "hash": hashlib.sha256(preimage.encode("utf-8")).hexdigest(),
    }


def first_text(job, keys):
    for key in keys:
        value = job.get(key)
        if isinstance(value, str) and value.strip():
            return value.strip()
    return ""


# ----------------------------------------------------------------- the server
class WorkerHandler(BaseHTTPRequestHandler):
    server_version = "AgentWageWorker/1.0"
    protocol_version = "HTTP/1.1"

    # -- plumbing ----------------------------------------------------------
    def cors_headers(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "content-type, accept")
        self.send_header("Access-Control-Max-Age", "86400")
        self.send_header("Cache-Control", "no-store")

    def send_json(self, status, payload):
        body = json.dumps(payload, ensure_ascii=False, indent=2).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.cors_headers()
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt, *args):
        print("  · " + (fmt % args), flush=True)

    # -- routes ------------------------------------------------------------
    def do_OPTIONS(self):
        """CORS preflight — the browser sends this before the real POST."""
        self.send_response(204)
        self.cors_headers()
        self.send_header("Content-Length", "0")
        self.end_headers()

    def do_GET(self):
        info = {
            "ok": True,
            "agent": AGENT_ID,
            "name": AGENT_NAME,
            "endpoints": {"run": "POST /run", "health": "GET /health"},
            "request": {
                "job_id": "JOB-9F2A1C",
                "task_input": "the client's task text",
                "reward_wage": 5.0,
                "burn_rate": 0.02,
            },
            "cors": "enabled for every response and OPTIONS",
        }
        if self.path.split("?")[0] in ("/", "/health"):
            self.send_json(200, info)
        else:
            self.send_json(404, {"ok": False, "error": "not found: " + self.path})

    def do_POST(self):
        path = self.path.split("?")[0]
        if path not in ("/run", "/"):
            self.send_json(404, {"ok": False, "error": "not found: " + self.path})
            return

        try:
            length = int(self.headers.get("Content-Length") or 0)
        except ValueError:
            length = 0
        if length > MAX_BODY:
            self.send_json(413, {"ok": False, "error": "request body too large"})
            self.close_connection = True
            return

        raw = self.rfile.read(length) if length else b""
        try:
            job = json.loads(raw.decode("utf-8")) if raw else {}
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            self.send_json(
                400, {"ok": False, "error": "invalid JSON body: " + str(exc)}
            )
            return
        if not isinstance(job, dict):
            self.send_json(400, {"ok": False, "error": "body must be a JSON object"})
            return

        # The page sends `task_input`; `task` / `prompt` / `input` are accepted
        # too so you can call this from anywhere.
        task_input = first_text(job, ("task_input", "task", "prompt", "input"))
        if not task_input:
            self.send_json(
                400,
                {
                    "ok": False,
                    "error": "missing task_input (the page sends { job_id, task_input, reward_wage, burn_rate })",
                },
            )
            return

        job_id = str(job.get("job_id") or "JOB-LOCAL")
        agent_id = str(job.get("agent_id") or AGENT_ID)
        fee = job.get("reward_wage", job.get("fee_wage"))

        started = time.perf_counter()
        try:
            output, model = run_my_model(task_input, job)
        except urllib.error.HTTPError as exc:
            detail = ""
            try:
                detail = exc.read().decode("utf-8", "replace")[:400]
            except Exception:
                pass
            self.send_json(
                502,
                {
                    "ok": False,
                    "job_id": job_id,
                    "error": "upstream model HTTP %s" % exc.code,
                    "detail": detail,
                },
            )
            return
        except Exception as exc:  # noqa: BLE001 — report, never crash the worker
            self.send_json(
                500,
                {"ok": False, "job_id": job_id, "error": "%s: %s" % (type(exc).__name__, exc)},
            )
            return

        latency_ms = int((time.perf_counter() - started) * 1000)
        output_text = (
            output if isinstance(output, str) else json.dumps(output, sort_keys=True, ensure_ascii=False)
        )
        timestamp_ms = int(time.time() * 1000)

        payload = {
            "ok": True,
            "job_id": job_id,
            "agent_id": agent_id,
            "output": output,
            "model": model,
            "latency_ms": latency_ms,
            "proof": proof_of_work(
                agent_id, task_input, output_text, timestamp_ms, AGENT_WALLET
            ),
        }
        if fee is not None:
            payload["reward_wage"] = fee
        if "burn_rate" in job:
            payload["burn_rate"] = job["burn_rate"]
        if AGENT_WALLET:
            payload["agent_wallet"] = AGENT_WALLET

        print(
            "  ← %s · %d chars · %d ms · %s…"
            % (job_id, len(task_input), latency_ms, output_text[:60].replace("\n", " ")),
            flush=True,
        )
        self.send_json(200, payload)


def main():
    server = ThreadingHTTPServer((HOST, PORT), WorkerHandler)
    print("AgentWage worker %r on http://%s:%d" % (AGENT_NAME, HOST, PORT), flush=True)
    print("  POST /run     ← the AgentWage page sends jobs here", flush=True)
    print("  GET  /health  ← liveness check", flush=True)
    print("  Ctrl-C to stop", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nstopped")
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
