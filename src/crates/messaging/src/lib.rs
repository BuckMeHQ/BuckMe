//! Thin RabbitMQ wrapper: one durable topic exchange, JSON payloads,
//! durable per-service queues bound by routing key.

use anyhow::Result;
use lapin::{
    BasicProperties, Connection, ConnectionProperties, Consumer, ExchangeKind,
    options::{
        BasicConsumeOptions, BasicPublishOptions, ExchangeDeclareOptions, QueueBindOptions,
        QueueDeclareOptions,
    },
    types::FieldTable,
};
use serde::Serialize;

pub use lapin::Channel;
pub use lapin::message::Delivery;
pub use lapin::options::{BasicAckOptions, BasicNackOptions};

use buckme_contracts::events::TOPIC_EXCHANGE;

/// Connects to RabbitMQ, retrying while the broker pod starts.
pub async fn connect(url: &str) -> Result<Connection> {
    let conn = buckme_common::retry("rabbitmq", 30, || async {
        Connection::connect(url, ConnectionProperties::default()).await
    })
    .await?;
    Ok(conn)
}

/// Opens a channel and makes sure the shared exchange exists.
pub async fn channel(conn: &Connection) -> Result<Channel> {
    let channel = conn.create_channel().await?;

    channel
        .exchange_declare(
            TOPIC_EXCHANGE.into(),
            ExchangeKind::Topic,
            ExchangeDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await?;

    Ok(channel)
}

pub async fn publish<T: Serialize>(channel: &Channel, routing_key: &str, event: &T) -> Result<()> {
    let payload = serde_json::to_vec(event)?;

    channel
        .basic_publish(
            TOPIC_EXCHANGE.into(),
            routing_key.into(),
            BasicPublishOptions::default(),
            &payload,
            BasicProperties::default()
                .with_content_type("application/json".into())
                .with_delivery_mode(2),
        )
        .await?
        .await?;

    Ok(())
}

/// Declares a durable queue, binds it to `routing_keys` and starts consuming.
pub async fn subscribe(channel: &Channel, queue: &str, routing_keys: &[&str]) -> Result<Consumer> {
    channel
        .queue_declare(
            queue.into(),
            QueueDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await?;
    for key in routing_keys {
        channel
            .queue_bind(
                queue.into(),
                TOPIC_EXCHANGE.into(),
                (*key).into(),
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await?;
    }
    let consumer = channel
        .basic_consume(
            queue.into(),
            format!("{queue}-consumer").into(),
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;
    Ok(consumer)
}
