# Traces and logs together

The `traces-and-logs` examples run a request handler with a multi-level span tree and a log line at every level, one of them on a spawned task.
In the Google Cloud console, open a trace in Trace Explorer and its "Logs" panel lists each entry under the span that emitted it, or open an entry in Logs Explorer and follow its trace link back to the waterfall.

![Trace with correlated logs in the Google Cloud console](../img/gcloud-traces-and-logs.png)

## With OTLP

Spans go to the Telemetry API through OTLP, and so do the log records in development mode.
`APP_MODE` (default `development`) picks the log sink:

- `development`: console lines, and the same entries over OTLP from the same builder, so that a run from a laptop shows the correlated entries in the console;
- `production`: JSON lines on stdout, which a logging agent on GKE, Cloud Run or GCE collects.

```rust,ignore
{{#include ../../../examples/traces_and_logs/otlp.rs:setup}}
```

```bash
PROJECT_ID=<your-google-project-id> cargo run --example traces-and-logs-otlp --features logs-otlp
PROJECT_ID=<your-google-project-id> APP_MODE=production cargo run --example traces-and-logs-otlp --features logs-otlp
```

The development mode writes every event to the terminal and over OTLP. In production, use one sink: JSON lines where an agent collects stdout, OTLP where none does.

## With the Cloud Trace API

Spans go to the Cloud Trace API and the entries to stdout, or to the Cloud Logging API:

```rust,ignore
{{#include ../../../examples/traces_and_logs/cloud_trace_api.rs:layers}}
```

```bash
PROJECT_ID=<your-google-project-id> cargo run --example traces-and-logs-cloud-trace-api --features trace-api,logs-api
```

The development mode of this example writes every event to the terminal and to the Cloud Logging API, so that a run from a laptop shows the correlated entries in the console. In production, use one sink: JSON lines where an agent collects stdout, the Cloud Logging API where none does.

## Global subscriber

Both examples install a global subscriber, because the workload carries a span onto another thread with `tokio::spawn` and `Instrument`. A scoped `with_default` subscriber is set only on its own thread.

The last console line of each example prints the trace ID together with direct links to Trace Explorer and Logs Explorer.

Full example available [here](https://github.com/abdolence/gcloud-observability-rs/blob/master/examples/traces_and_logs/otlp.rs).
