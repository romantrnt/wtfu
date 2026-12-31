mod audio;
mod mcp;
mod store;
mod ui;
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, Local, NaiveTime, TimeDelta, TimeZone, Utc};
use crossterm::{event::KeyCode::*, terminal::size};
use std::time::{Duration, Instant};
use store::{Alarm, Store};

const HELP: &str = "WTFU — Wake The Fuck Up
  wtfu                          set alarms interactively
  wtfu 07:30 10:00 [--agent]    next local occurrences, up to 20
  wtfu status | stop [NUMBER] | resume
  wtfu mcp                      local stdio server
  wtfu demo [grid]              silent preview
  wtfu test                     play three seconds of audio
Use --headless to run without a terminal. Keep the process and computer awake.
Tab select, Enter dismiss one, Esc/q/Ctrl-C cancel all. No snooze.";

fn next<T: TimeZone>(now: &DateTime<T>, text: &str) -> Result<DateTime<Utc>> {
    let time = NaiveTime::parse_from_str(text, "%H:%M").context("expected HH:MM")?;
    ensure!(text == time.format("%H:%M").to_string(), "expected HH:MM");
    let today = now.date_naive();
    for date in [today, today.succ_opt().context("date overflow")?] {
        let result = now.timezone().from_local_datetime(&date.and_time(time));
        ensure!(
            result.clone().earliest().is_some(),
            "nonexistent local time {date} {time}"
        );
        for t in [result.clone().earliest(), result.latest()]
            .into_iter()
            .flatten()
        {
            if t > *now {
                return Ok(t.to_utc());
            }
        }
    }
    bail!("no upcoming occurrence")
}
fn main() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let headless = args.contains(&"--headless".to_string());
    let mut agent = args.contains(&"--agent".to_string());
    args.retain(|a| a != "--headless" && a != "--agent");
    let cmd = args.first().map(String::as_str).unwrap_or("");
    match cmd {
        "-h" | "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        "--version" => {
            println!("wtfu {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "mcp" => return mcp::serve(),
        "test" => {
            ensure!(args.len() == 1, "{HELP}");
            let _player = audio::start(false)?;
            std::thread::sleep(Duration::from_secs(3));
            return Ok(());
        }
        "status" | "stop" => {
            ensure!(args.len() <= 2, "{HELP}");
            let index = args.get(1).map(|s| s.parse()).transpose()?;
            println!("{}", Store::open()?.control(cmd == "stop", false, index)?);
            return Ok(());
        }
        "demo" => {
            ensure!(args.len() == 1 || args == ["demo", "grid"], "{HELP}");
            let _screen = ui::open()?;
            let start = Instant::now();
            let mut last = None;
            loop {
                let sec = start.elapsed().as_secs_f32();
                if sec >= 12. {
                    return Ok(());
                }
                let first = if sec < 3. {
                    61
                } else if sec < 6. {
                    60
                } else {
                    0
                };
                let tiles = [first, 87, 135, 222];
                let key = (first, size()?);
                if first == 0 || last != Some(key) {
                    last = Some(key);
                    ui::draw(
                        if args.len() == 2 { &tiles } else { &tiles[..1] },
                        size()?,
                        sec * 1.57,
                        None,
                    )?;
                }
                if ui::key(Duration::from_millis(100))?.is_some() {
                    return Ok(());
                }
            }
        }
        _ => (),
    }
    let store = Store::open()?;
    store.claim()?;
    let mut alarms = store.read()?;
    let now = Utc::now();
    let old_len = alarms.len();
    alarms.retain(|a| {
        !store.stopped(a) && a.due.signed_duration_since(now) > -TimeDelta::minutes(10)
    });
    if old_len != alarms.len() {
        store.save(&alarms)?;
    }
    let resume = cmd == "resume";
    ensure!(
        resume || alarms.is_empty(),
        "interrupted alarms exist. Use wtfu resume or wtfu stop"
    );
    ensure!(!resume || !alarms.is_empty(), "no recoverable alarms");
    ensure!(!headless || !args.is_empty(), "{HELP}");
    let _screen = if headless { None } else { Some(ui::open()?) };
    if !resume {
        if args.is_empty() {
            let Some((times, opt)) = ui::setup(agent)? else {
                return Ok(());
            };
            args = times;
            agent = opt;
        }
        ensure!(args.len() <= 20, "maximum 20 alarms");
        let now = Local::now();
        for t in args {
            alarms.push(Alarm::new(next(&now, &t)?, t == "10:00", agent));
        }
        alarms.sort_by_key(|a| a.due);
        store.save(&alarms)?;
    }
    run(store, alarms, headless)
}

fn minutes(left: i64) -> u64 {
    (left.max(0) as u64).div_ceil(60000)
}
fn run(store: Store, mut alarms: Vec<Alarm>, headless: bool) -> Result<()> {
    let mut focus = None;
    let mut player = None;
    let mut ten = false;
    let mut failed = false;
    let mut retry = Instant::now();
    let mut previous = None;
    let epoch = Instant::now();
    let mut started = std::collections::HashMap::new();
    let mut dismiss = None;
    loop {
        let now = Utc::now();
        let len = alarms.len();
        let mut removed = vec![];
        let mut index = 0;
        alarms.retain(|a| {
            let keep = Some(index) != dismiss
                && !store.stopped(a)
                && now.signed_duration_since(a.due) < TimeDelta::minutes(10)
                && !started
                    .get(&a.id)
                    .is_some_and(|t: &Instant| t.elapsed().as_secs() >= 600);
            index += 1;
            if !keep {
                removed.push(a.clone());
            }
            keep
        });
        dismiss = None;
        if alarms.len() != len {
            store.save(&alarms)?;
            for a in &removed {
                store.clean(a);
            }
            focus = None;
            if alarms.is_empty() {
                break;
            }
        }
        let values: Vec<_> = alarms
            .iter()
            .map(|a| {
                if now >= a.due {
                    started.entry(a.id.clone()).or_insert_with(Instant::now);
                }
                if started.contains_key(&a.id) {
                    0
                } else {
                    minutes((a.due - now).num_milliseconds())
                }
            })
            .collect();
        let ringing = values.contains(&0);
        let needs_ten = alarms.iter().zip(&values).any(|(a, &v)| v == 0 && a.ten);
        if !ringing || needs_ten != ten {
            player = None;
        }
        if ringing && player.is_none() && Instant::now() >= retry {
            ten = needs_ten;
            match audio::start(ten) {
                Ok(p) => player = Some(p),
                Err(e) => {
                    eprintln!("Audio unavailable ({e}), retrying");
                    failed = true;
                    retry = Instant::now() + Duration::from_secs(5);
                }
            }
        }
        let wait = Duration::from_millis(if ringing { 100 } else { 350 });
        if headless {
            std::thread::sleep(wait);
            continue;
        }
        let frame = (values.clone(), size()?, focus);
        if ringing || previous.as_ref() != Some(&frame) {
            ui::draw(
                &values,
                frame.1,
                epoch.elapsed().as_secs_f32() * std::f32::consts::FRAC_PI_2,
                focus,
            )?;
            previous = Some(frame);
        }
        match ui::key(wait)? {
            Some(Esc | Char('q')) => {
                store.save(&[])?;
                break;
            }
            Some(Tab) => focus = Some(focus.map_or(0, |i| (i + 1) % alarms.len())),
            Some(Enter) => {
                dismiss = Some(
                    focus
                        .or_else(|| values.iter().position(|&v| v == 0))
                        .unwrap_or(0),
                )
            }
            _ => (),
        }
    }
    ensure!(!failed, "audio output failed during this session");
    Ok(())
}
#[test]
fn rollover() {
    let now = DateTime::parse_from_rfc3339("2026-04-04T10:00:00+03:00").unwrap();
    assert_eq!(
        next(&now, "10:00").unwrap(),
        now.to_utc() + TimeDelta::days(1)
    );
    assert!(next(&now, "24:00").is_err());
    assert_eq!(minutes(3600001), 61);
    assert_eq!(minutes(3600000), 60);
    assert_eq!(minutes(-10), 0);
}
