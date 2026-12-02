#![no_std]

use core::time::Duration;

use commons::tank::Action;
use myrmic_sdk::gateway::{self, Asset, HttpRequest, Socket, WsEvent, WsMessage};
use myrmic_sdk::{Bytes, Callback, Decoder, Encoder, InMemory, Metadata, Sri, String, Vec, format};
use serde::{Deserialize, Serialize};
use textus::Embed;

/// The arena's web display, built by `bun run build` in `battle-arena/web`.
#[derive(textus::Embed)]
#[embed(path = "assets")]
struct Assets;

/// Where the arena is served. The page connects to `ws` beside itself, so a
/// display opened at `/arena/` finds the socket at `/arena/ws`.
const MOUNT: &str = "/arena";

/// How many tanks a display takes before the next one gets any, so nobody
/// plays alone while there are people to play with.
const FILL: usize = 3;

/// How long a tank can go without a command before it is taken off its
/// display.
const IDLE: Duration = Duration::from_secs(60);
/// How often idle tanks are looked for.
const SWEEP: Duration = Duration::from_secs(5);

/// The longest swarm name a tank is labelled with, in bytes.
const NAME_LEN: usize = 64;

/// The payload of the `tank` command a player's cell sends: `commons`'
/// `tank::Command`, whose name a device may leave out.
#[derive(Debug, Clone, Serialize, Deserialize, myrmic_sdk::Message)]
pub struct TankCommand {
    /// The action, and whatever it takes, alongside the label.
    #[serde(flatten)]
    pub action: Action,
    /// The tank to drive: every cell that sends the same name drives the same
    /// tank, which is labelled with it. Without one, a cell gets a tank of its
    /// own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl TankCommand {
    /// `action` with no label.
    fn of(action: Action) -> Self {
        Self { action, name: None }
    }
}

/// A tank message as the display reads it: `TankMessage` in `src/messages.ts`.
#[derive(Debug, Clone, Serialize, Deserialize, myrmic_sdk::Message)]
struct ToDisplay {
    /// Always `"tank"`.
    #[serde(rename = "type")]
    kind: String,
    player: String,
    #[serde(flatten)]
    command: TankCommand,
    /// Why a tank is leaving: `"idle"` when the router took it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

/// A tank on a display, and everyone driving it.
struct Tank {
    /// The display's `player`: the tank's name, or, for a cell that sent none,
    /// that cell's id.
    id: String,
    /// The display it is on.
    socket: Socket,
    /// When its last command arrived, from any of its cells, as this
    /// runtime's uptime.
    seen: Duration,
}

/// Who is connected, and which display each tank is on.
///
/// Kept in memory only: a socket does not outlive this incarnation, so after a
/// restart the displays reconnect and each tank joins again on its next
/// command.
struct Arena {
    /// The displays connected to the socket.
    sockets: Vec<Socket>,
    /// Every tank on a display.
    tanks: Vec<Tank>,
    /// The round-robin's next display, once every display is full.
    next: usize,
}

static ARENA: InMemory<Arena> = InMemory::new(Arena {
    sockets: Vec::new(),
    tanks: Vec::new(),
    next: 0,
});

#[myrmic_sdk::init]
fn init(md: Metadata) -> myrmic_sdk::Result {
    gateway::assets(md.id).upload(Assets::iter())?;
    gateway::mount(MOUNT, Callback::of::<on_req>())?;
    // Timers die with the incarnation, so this is re-armed on every start. The
    // sweep runs for the router's whole life, so its handle is never needed: a
    // dropped one does not cancel it.
    let _ = myrmic_sdk::interval(Callback::of::<sweep>(), SWEEP).build()?;

    let _ = myrmic_sdk::info!("battle arena up on {MOUNT} (id={:?})", md.id).ok();
    Ok(())
}

/// `/ws` is the displays' socket; everything else is the display itself.
#[myrmic_sdk::cmd]
fn on_req(_md: Metadata, req: HttpRequest<'_>) -> myrmic_sdk::Result {
    if req.path == "/ws" {
        return req.upgrade(Callback::of::<on_ws>());
    }

    let asset = Asset::new(req.path).index("/index.html");
    req.asset(asset)
}

#[myrmic_sdk::cmd]
fn on_ws(_md: Metadata, event: WsEvent) -> myrmic_sdk::Result {
    let mut arena = ARENA.try_borrow_mut()?;
    match event {
        // Commands can be redelivered, so an open may arrive twice.
        WsEvent::Open(socket) => {
            if !arena.sockets.contains(&socket) {
                arena.sockets.push(socket);
            }
            let _ = myrmic_sdk::info!("display connected ({} open)", arena.sockets.len()).ok();
        }
        // Its tanks are let go, to join another display on their next command.
        WsEvent::Closed(socket) => {
            arena.sockets.retain(|open| *open != socket);
            arena.tanks.retain(|tank| tank.socket != socket);
            let _ = myrmic_sdk::info!("display disconnected ({} open)", arena.sockets.len()).ok();
        }
        // A display only listens.
        WsEvent::Message(..) => {}
    }
    Ok(())
}

/// A player's tank action. The first one for a tank puts it on a display;
/// every one after that, from any cell sending its name, is forwarded to that
/// display.
///
/// An empty payload is a `fire`, so a device with one button can send nothing
/// else.
///
/// The payload is decoded here rather than by the macro: a decode error there
/// fails the handler, and a failed command is redelivered, so one malformed
/// message would be retried forever. Here it is logged and dropped.
#[myrmic_sdk::cmd]
fn tank(md: Metadata, payload: Bytes) -> myrmic_sdk::Result {
    let player = md.sender;
    let mut command = if payload.is_empty() {
        TankCommand::of(Action::Fire)
    } else {
        match TankCommand::from_bytes(payload) {
            Ok(command) => command,
            Err(err) => {
                let _ = myrmic_sdk::warn!("dropping malformed tank command from {player}: {err}").ok();
                return Ok(());
            }
        }
    };
    command.name = command.name.filter(|name| !name.is_empty());
    let id = command.name.clone().unwrap_or_else(|| format!("{player}"));
    let now = myrmic_sdk::uptime()?;
    let mut arena = ARENA.try_borrow_mut()?;

    let Some(socket) = arena.seen(&id, now) else {
        // New tank: a display of its own, and the tank on it.
        let Some(socket) = arena.assign() else {
            let _ = myrmic_sdk::warn!("no display connected; dropping {:?} from {player}", command.action).ok();
            return Ok(());
        };
        let _ = myrmic_sdk::info!("{player} brought {id} onto display {:?}", socket.ctx()).ok();
        let join = TankCommand {
            name: Some(command.name.unwrap_or_else(|| label(player))),
            ..TankCommand::of(Action::Join)
        };
        send(socket, &id, join, None)?;
        arena.tanks.push(Tank { id, socket, seen: now });
        return Ok(());
    };

    if command.action == Action::Leave {
        // For everyone driving it; its next command, from any of them, joins
        // again.
        arena.tanks.retain(|known| known.id != id);
    }
    send(socket, &id, command, None)
}

/// Takes every tank that has gone [`IDLE`] off its display. Its next command
/// joins again.
#[myrmic_sdk::cmd]
fn sweep(_md: Metadata) -> myrmic_sdk::Result {
    let now = myrmic_sdk::uptime()?;
    let mut arena = ARENA.try_borrow_mut()?;

    let (idle, active) = core::mem::take(&mut arena.tanks)
        .into_iter()
        .partition(|tank: &Tank| now.saturating_sub(tank.seen) >= IDLE);
    arena.tanks = active;

    for tank in idle {
        let _ = myrmic_sdk::info!("{} went idle", tank.id).ok();
        let leave = TankCommand::of(Action::Leave);
        // One display gone wrong shouldn't keep the others' tanks around.
        let _ = send(tank.socket, &tank.id, leave, Some("idle"));
    }
    Ok(())
}

impl Arena {
    /// Marks the tank `id` as heard from at `now`, and returns the display it
    /// is on.
    fn seen(&mut self, id: &str, now: Duration) -> Option<Socket> {
        let known = self.tanks.iter_mut().find(|known| known.id == id)?;
        known.seen = now;
        Some(known.socket)
    }

    /// The display a new tank goes on: the first, in the order they
    /// connected, with fewer than [`FILL`] tanks; or, once every display has
    /// that many, the next one round-robin.
    fn assign(&mut self) -> Option<Socket> {
        let filling = self.sockets.iter().copied().find(|socket| self.tanks_on(*socket) < FILL);
        if filling.is_some() {
            return filling;
        }
        let socket = *self.sockets.get(self.next % self.sockets.len().max(1))?;
        self.next = self.next.wrapping_add(1);
        Some(socket)
    }

    fn tanks_on(&self, socket: Socket) -> usize {
        self.tanks.iter().filter(|tank| tank.socket == socket).count()
    }
}

/// The label for `player`'s tank when its device didn't send one: the name its
/// cell has in the swarm, or else the start of its id.
///
/// Looking the name up is a db round trip, so this is only called on join.
fn label(player: Sri) -> String {
    match myrmic_sdk::name_of::<NAME_LEN>(player) {
        Ok(Some(name)) => return String::from(name.as_str()),
        Ok(None) => {
            let _ = myrmic_sdk::info!("{player} has no name; labelling it by id").ok();
        }
        Err(error) => {
            let _ = myrmic_sdk::warn!("couldn't look up {player}'s name: {error}").ok();
        }
    }
    format!("{player}").chars().take(6).collect()
}

/// Tells the display on `socket` about the tank `id`.
fn send(
    socket: Socket,
    id: &str,
    command: TankCommand,
    reason: Option<&str>,
) -> myrmic_sdk::Result {
    let message = ToDisplay {
        kind: String::from("tank"),
        player: String::from(id),
        command,
        reason: reason.map(String::from),
    };
    let json = String::from_utf8(message.to_bytes()?).map_err(|_| "message is not utf-8")?;
    socket.send(WsMessage::Text(json))
}
