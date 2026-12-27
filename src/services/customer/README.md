<div>
  <div align="center" style="display: block; text-align: center;">
    <img src="https://avatars.githubusercontent.com/u/373980178" height="120" width="120" style="border-radius: 100%;" />
  </div>
  <h1 align="center">BuckMe · Customer Service</h1>
  <h4 align="center">Customer related database, domain rules and services</h4>
</div>

## Getting Started

1. Create a copy of the `.env` file

```bash
cp ./.env.example ./.env
```

2. Run Docker Services

```bash
docker compose up -d
```

3. Run the server

```bash
cargo r
```

## Architecture

C4 container diagram (level 2) of the Customer Service.

```mermaid
C4Container
    title Container diagram for the BuckMe Customer Service

    Person(client, "API Client", "Calls the service over HTTP or gRPC")
    System_Ext(consumers, "Event Consumers", "Other BuckMe services subscribed to customer events")

    System_Boundary(customer, "Customer Service") {
        Container(http, "HTTP Interface", "Rust, axum", "REST API under /api/v1: GET and POST /customers, GET /customers/{id}")
        Container(grpc, "gRPC Interface", "Rust, tonic", "CustomerService.GetCustomer")
        Container(app, "Application Layer", "Rust", "CustomerService use cases, generic over repository and event ports")
        Container(domain, "Domain Layer", "Rust", "Customer, Email, NID and Country models, ports and errors")
        Container(infra, "Infrastructure Layer", "Rust, sqlx, lapin", "Postgres repository and RabbitMQ event publisher adapters")
    }

    ContainerDb(db, "Customers Database", "PostgreSQL", "Stores customers; schema from ./migrations")
    ContainerQueue(mq, "Message Broker", "RabbitMQ", "Topic exchange buckme.events, routing key customer.created")

    Rel(client, http, "Uses", "HTTP/JSON")
    Rel(client, grpc, "Uses", "gRPC")
    Rel(http, app, "Calls")
    Rel(grpc, app, "Calls")
    Rel(app, domain, "Uses")
    Rel(infra, domain, "Implements ports of")
    Rel(app, infra, "Persists and publishes through")
    Rel(infra, db, "Reads and writes", "SQL")
    Rel(infra, mq, "Publishes events", "AMQP")
    Rel(mq, consumers, "Delivers events to", "AMQP")
```
