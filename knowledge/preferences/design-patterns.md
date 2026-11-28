# Design Patterns

Examples use pseudocode (see `../README.md`).

I like design patterns a lot, but you need to be careful about where to use them.

- [SHOULD] If the problem is simple and two `if/else` conditions handle it, leave it that way.
- [SHOULD] If it is more complex and requires different actions, behavior or configuration logic, think about which design pattern fits best.

The catalog is in `../design-patterns/`. This file is my criteria for using it.

## Example where a pattern is worth it

A CRM application handles several communication channels (Telegram, WhatsApp, Instagram).

```
function send_through_telegram(message) { ... }
function send_through_whatsapp(message) { ... }
function send_through_instagram(message) { ... }

function send_message(channel: string, message: string)
  if channel == "Telegram"
    send_through_telegram(message)
    return
  if channel == "Instagram"
    send_through_instagram(message)
    return
  if channel == "Whatsapp"
    send_through_whatsapp(message)
    return
```

Here the Strategy pattern is better. If a new channel such as `Messenger` or `Discord` is added later, the code that already works is not affected, and neither is the related business logic (saving the message, notifying the UI, and so on).

```
interface MessagingTransport
  send(message: string)

telegram: MessagingTransport = { send: message -> telegram_api.send(message) }
instagram: MessagingTransport = { send: message -> instagram_api.send(message) }
whatsapp: MessagingTransport = { send: message -> whatsapp_api.send(message) }

transport_by_channel = {
  "Telegram": telegram,
  "Whatsapp": whatsapp,
  "Instagram": instagram,
}

function resolve_transport(channel: string): MessagingTransport
  transport = transport_by_channel[channel]
  if transport is missing
    fail("unknown channel: " + channel)
  return transport

function send_message(channel: string, message: string)
  resolve_transport(channel).send(message)
```

## Example where a pattern is overengineering

Calculating the 24-hour attention window of the CRM for two channels (WhatsApp or Messenger), stored in different database tables. A single conditional expression is enough.

```
function get_whatsapp_window(contact_id, current_date)
  window = whatsapp_windows.find_one(contact_id)
  // ...

function get_messenger_window(contact_id, current_date)
  window = messenger_windows.find_one(contact_id)
  // ...

function get_attention_window(channel, contact_id, current_date = now())
  if channel == "Whatsapp"
    return get_whatsapp_window(contact_id, current_date)
  else
    return get_messenger_window(contact_id, current_date)
```

The difference: in the first case each variant has its own behavior and the set of variants keeps growing. In the second there are two fixed variants and one line of difference.
