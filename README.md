# Actix-ws hang (historical use only)

This demo is not needed. Actix-ws 0.4.0 fixed the bug that this app
demonstrated.

## Ancient Info

This is a test case that shows that when using the `wss:` protocol,
actix-ws's stream doesn't end when the connection is abruptly closed,
at least not on my Mac laptop. When the protocol is `ws:`, the stream
does end.

## To test

In one terminal:
```
cargo r
```

In another, use:

```
websocat ws://localhost/ws/
^C
websocat wss://localhost/ws/
^C
```

In the first terminal, I see:
```
   Compiling actix-ws-hang v0.1.0 (/Users/ctm/playpens/actix-web/actix-ws-hang)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
     Running `target/debug/actix-ws-hang`
[INFO  actix_server::builder] starting 12 workers
[INFO  actix_server::server] Actix runtime found; starting in Actix runtime
[INFO  actix_server::server] starting service: "actix-web-service-0.0.0.0:80", workers: 12, listening on: 0.0.0.0:80
[INFO  actix_server::server] starting service: "actix-web-service-0.0.0.0:443", workers: 12, listening on: 0.0.0.0:443
[INFO  actix_ws_hang] entering stream loop
[INFO  actix_ws_hang] exited stream loop
[INFO  actix_web::middleware::logger] 0.759152 101 0 "GET /ws/ HTTP/1.1"
[INFO  actix_ws_hang] entering stream loop
[INFO  actix_web::middleware::logger] 0.551743 101 0 "GET /ws/ HTTP/1.1"
```

It doesn't matter what order I do the protocols in, every time I use `ws:`,
I get an `exited stream loop` message and every time I use `wss:`, I don't.

I added the middleware logger so that it's clear that actix-web can
detect that the WebSocket has been closed.  If you're watching the
first terminal when you do the "Control-C"s in the second terminal,
you'll see that the log line appears after you Control-C.  Apparently
that's not the case if session is allowed to drop, which is why I left
the ping pong code in even though this is meant to be a minimal demo.
