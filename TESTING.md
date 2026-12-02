# Testing the workshop

## Why, and in what order

Tonight's evening runs in this order: the **failover demo** (slide 7), then the **arena** comes up, then attendees build the **six exercises**, ending with their tank firing in the arena. This test walks the same path, on real boards, so nothing happens for the first time in front of the room.

1. **Prep** the laptop, so the boards can find it.
2. **Run the failover demo** and clean it up: it uses the same port as the arena.
3. **Start the arena**: the exercises' last two steps talk to it.
4. **Flash the six exercises** on one board, checking each outcome.
5. **Clean up.**

Each step has: what it proves, the command, what you should see, and a line for your result. Write down every problem in the table at the end.

| Folder | Short name below |
|---|---|
| `~/Desktop/workshop/dev-workshop-attendee` | `attendee/` |
| `~/Desktop/workshop/dev-workshop-host` | `host/` |

**You need:** 3 NanoC6 (2 for the demo, 1 for the exercises), data USB-C cables, the RuuviTag, one 2.4 GHz Wi-Fi for the laptop and the boards.

Date: ________  Wi-Fi: ________

---

## 0. Prep the laptop

The boards find the laptop by multicast and then connect on a changing port, which the firewall would block. IPv6 must be on (the Host Guide checks it too), and the CLI must be the version attendees use.

```sh
myrmic --version
sudo ufw disable
cat /proc/sys/net/ipv6/conf/all/disable_ipv6
```

**Expected:** `myrmic 0.7.1` · firewall off · `0`
**Result:** ☐ pass ☐ fail · notes: ________

**Wi-Fi.** Everything is set to `MyrmicNest` / `nest-failover-dance-cake`. On another network:

- demo: edit `attendee/failover-demo/firmware/nano-c6/src/wifi.rs` (put it back afterwards);
- exercises: use your values in `WIFI_SSID` / `WIFI_PASS` (section 3).

---

## 1. The failover demo

This is the demo from slide 7: a Sensor Cell on one board moves to the other board when you unplug it. We test it first because it's the first thing the room sees, and because it must be fully stopped before the arena starts.

### 1.1 Flash the two boards

Both boards get the same firmware, each with its own name. One board plugged in at a time; Ctrl+C when it's up.

```sh
cd ~/Desktop/workshop/dev-workshop-attendee/failover-demo/firmware/nano-c6
myrmic flash . --name nano-c6-1 --monitor
myrmic flash . --name nano-c6-2 --monitor
```

**Expected:** each board flashes green 3 times after it starts. (Build error `UnknownIssuer`? See the end of `failover-demo/README.md`.)
**Result:** ☐ pass ☐ fail · build time: ____ · notes: ________

### 1.2 Start the laptop runtime

The laptop is the third Node: it will host the Collector and the dashboard. Plug both boards in, RuuviTag next to them. In **a new terminal**, and leave it running:

```sh
cd ~/Desktop/workshop/dev-workshop-attendee/failover-demo
myrmic runtime start runtime.yml --name rustlab-linux --tmp
```

**Expected:** it starts and keeps running.
**Result:** ☐ pass ☐ fail · notes: ________

### 1.3 Deploy the demo

Now the three Nodes see each other, so the Swarm can place the two Cells: the Collector on the laptop, the Sensor on one board. In another terminal:

```sh
cd ~/Desktop/workshop/dev-workshop-attendee/failover-demo
myrmic network --once
myrmic deploy app.yml
myrmic cells --once
```

**Expected:**
- `network`: `rustlab-linux`, `nano-c6-1`, `nano-c6-2`
- `cells`: `rustlab-collector`, `rustlab-sensor`
- http://localhost:8080/rustlab/ shows the active board, temperature, humidity
- the active board flashes green every 2 s

**Result:** ☐ pass ☐ fail · notes: ________

### 1.4 Unplug: the failover

This is the moment of the demo. When the active board disappears, its lease runs out and the Swarm restarts the Sensor on the other board, with no server deciding.

1. Unplug the active board. Start a timer.
2. Plug it back in; wait until it's in `myrmic network --once`.
3. Optional: unplug the other one, to test the way back.

**Expected:** within 30–45 s the other board flashes, the dashboard shows its name, the earlier readings are still there.
**Result:** ☐ pass ☐ fail · switch took: ____ s · back the other way: ____ s · notes: ________

### 1.5 Clean up the demo

The demo's runtime uses port 8080, like the arena, and its boards would join the arena's Swarm. So it all goes before section 2.

```sh
myrmic delete rustlab --app
```

Then: **Ctrl+C** in the runtime's terminal, and **unplug both demo boards**.

**Expected:** runtime stopped, demo boards off.
**Result:** ☐ done

---

## 2. Start the arena

The arena is the router Cell, in a Docker container. Exercises 5 and 6 send it Commands, so it must be up before you start them.

```sh
cd ~/Desktop/workshop/dev-workshop-host
./host.sh start
```

In another terminal, keep the router's log open: it shows each Command that arrives.

```sh
cd ~/Desktop/workshop/dev-workshop-host && ./host.sh logs
```

**Expected:** "Ready", and http://localhost:8080/arena/ shows the arena.
**Result:** ☐ pass ☐ fail · notes: ________

---

## 3. The six exercises

Now the attendee's path, on the third board. Each step flashes the finished solution from that exercise's folder. If a step works here, the slides and the repo agree for that step. Each step adds one thing to the last, so test them in order.

Once per terminal:

```sh
export WIFI_SSID=MyrmicNest WIFI_PASS=nest-failover-dance-cake
cd ~/Desktop/workshop/dev-workshop-attendee/exercises
```

Ctrl+C stops the monitor between steps.

### 3.1 Hello

The first code on the chip: a task that logs every half second.

```sh
cd 01-hello && myrmic flash --monitor; cd ..
```

**Expected:** `hello` every half second.
**Result:** ☐ pass ☐ fail · build time: ____ · notes: ________

### 3.2 Join the Swarm

The same code, flashed again with Wi-Fi and a name (Wi-Fi comes from the `export`). Because `setup` returns, the board now joins the Swarm.

```sh
cd 01-hello && myrmic flash --name tester --monitor; cd ..
myrmic network --once          # in another terminal
```

**Expected:** `tester` in the list.
**Result:** ☐ pass ☐ fail · notes: ________

### 3.3 Status LED

The board now shows how far it got into the Swarm, on its LED.

```sh
cd 03-status-led && myrmic flash --name tester --monitor; cd ..
```

**Expected:** the LED goes off → fast flash → slow flash → solid; the log prints one `[status]` line per step.
**Result:** ☐ pass ☐ fail · notes: ________

### 3.4 Button

The board now reads its button, debounced, while the LED keeps working.

```sh
cd 04-button && myrmic flash --name tester --monitor; cd ..
```

**Expected:** one press = one `[button] clicked` line, also when holding the button.
**Result:** ☐ pass ☐ fail · notes: ________

### 3.5 Send a Command

The board now becomes a Cell and sends a Command to the router on each press. The payload is still four placeholder bytes.

```sh
cd 05-send-command && myrmic flash --name tester --monitor; cd ..
```

**Expected:** no error after a press. **No tank moves**: the router's log says `dropping malformed tank command`. That's correct: the bytes aren't a tank command, but they did reach the router.
**Result:** ☐ pass ☐ fail · notes: ________

### 3.6 Tanks

The last step replaces the bytes with a real tank command: the goal of the evening.

```sh
cd 06-tanks && myrmic flash --name tester --monitor; cd ..
```

**Expected:** first press: your tank (`your-team`) appears in the arena. Next presses: it fires.
**Result:** ☐ pass ☐ fail · notes: ________

### 3.7 Optional: the real attendee run

3.1–3.6 test the solutions. Attendees start from an empty project and type. Do that once, to feel the timing and the mistakes they'll make.

```sh
cd ~ && myrmic new my-firmware -f && cd my-firmware
cargo update -p esp-hal --precise 2d554a6b3bfff7b73d76ba97db158ff280f01876
```

Then type each step into `src/main.rs` from the slides, and flash as above.

**Expected:** the same outcomes as 3.1–3.6.
**Result:** ☐ pass ☐ fail · total time: ____ · notes: ________

---

## 4. Clean up

Put the laptop back as it was.

```sh
cd ~/Desktop/workshop/dev-workshop-host && ./host.sh stop
sudo ufw enable
rm -rf ~/my-firmware          # only if you did 3.7
```

Put `wifi.rs` back to `MyrmicNest` if you changed it.

**Result:** ☐ done

---

## Problems found

| # | Step | What happened | Fix |
|---|---|---|---|
| 1 | | | |
| 2 | | | |
| 3 | | | |
