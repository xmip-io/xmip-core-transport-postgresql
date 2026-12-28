# xmip-core-transport-postgresql

PostgreSQL transport: a Receive Location runs a query and each row is one
Stream; a Send Location inserts a Stream as one row. A technology of
[xmip-core-transport](https://github.com/xmip-io/xmip-core-transport).

The transport is every SQL technology's, `transport::sql::SqlTransport`, over
this crate's `PostgreSql` wire: its name and schemes, its settings, the
PostgreSQL dialect, the client, and the far end its loopback serves
(`accept_one`, `taken`). The protocol — the frontend/backend protocol 3.0 in
its simple query flow, both halves — is
[xmip-core-library-postgresql](https://github.com/xmip-io/xmip-core-library-postgresql)'s,
which the archive target speaks too.

## Rows and the payload column

The SQL it writes and its far end reads — double-quoted identifiers, string
literals, the bytea hex form, the one INSERT with its table and column
always quoted identifiers so a target can name nothing but them, and a
statement's verb — is PostgreSQL's as `xmip-core-library-sql` writes it
(`sql::POSTGRESQL`), the one SQL in the estate.

Where a send target puts its row — `<scheme>://host:port/<database>/<table>/<column>`,
`host:port/<database>/<table>/<column>` or `<table>/<column>` — is
`xmip-core-transport`'s `sql` module; this crate hands it its schemes,
`postgresql` and `postgres`.

The payload column holds bytes unless the Location declares otherwise (ADR-0038:
a payload is bytes). `column = "binary"`, the default, writes every Stream in
the bytea hex form, `\x…`, and reads a value back only from that form;
`column = "text"` decodes the Stream strictly in its `encoding` and encodes a
value read back to that form. A Stream or a value that is not its declared
form is refused, never repaired. The two settings and the rule are
`xmip-core-transport`'s `sql` module, shared by every SQL transport.

A Send Location inserts on a connection logged in once per server and database
and kept (`transport::Pool`). A Receive Location runs its query on a connection
kept the same way, replaced where the server closed it.

## Acknowledgement

`accept` is every SQL technology's (`transport::sql::accept`): [xmip-core-transport](https://github.com/xmip-io/xmip-core-transport)'s README. On PostgreSQL it is a statement — `DELETE FROM inbox WHERE id = $1`, an `UPDATE` of a status column — with the row's name in place of `$1`, PostgreSQL's first parameter, written as PostgreSQL's string literal; it runs on the connection kept for the server and database, one round trip per accepted row. A query that consumes as it reads is a `DELETE … RETURNING`.

## Security

- **The wire.** In the clear on receive and on send.
- **Login.** A configured password is refused before connecting until verified TLS is available. A server asking for a password on a connection without credentials is refused too. Only isolated loopback fixtures exercise clear password authentication.
- **Not spoken yet.** TLS (Transport Layer Security), which PostgreSQL starts by its `SSLRequest`, and the SCRAM-SHA-256 (Salted Challenge Response Authentication Mechanism) and MD5 password logins; a server that asks for either is told this crate does not speak it (open problem 278).

## The declaration

`src/declaration.rs` declares the settings and the schemes `postgresql` and `postgres`, which the wire hands `transport::sql`'s `Configured`; the crate builds with its `declaration` feature alone, as the capability's guide says: [The declaration](https://github.com/xmip-io/xmip-core-transport/blob/main/doc/adding-a-transport.md#the-declaration). Every setting is what every SQL Location declares (`transport::sql`).

| setting | side | default | what it sets |
| --- | --- | --- | --- |
| `user` | both | required | the user logged in as |
| `database` | both | required | the database logged in to, and a target's where it names none |
| `query` | receive | `SELECT id, payload FROM inbox ORDER BY id` | the query a receive runs |
| `accept` | receive | required unless `query_consumes` | the statement run once a row's cycle accepted it |
| `query_consumes` | receive | `false` | the query consumes the rows it reads, so no `accept` is needed |
| `column` | both | `binary` | whether the payload column holds bytes or text |
| `encoding` | both | `utf-8` | the Unicode form of a text column's Stream |
| `timeout` | both | optional | how long a server stopping mid-answer is waited on |

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
