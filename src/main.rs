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
  --mix FILE     layer a local sound, repeat for a second track
  --pulse        six-second background fade while ringing (default off)
  --reduce-motion   freeze animation and disable fades
  --duration SEC    ringing window, 15 to 600 seconds
Setup: M mixer, P background pulse, A agent, + queue, Enter arm.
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
    let mut args = Vec::new();
    let mut input = std::env::args().skip(1);
    let mut mix = audio::Mix::default();
    let mut headless = false;
    let mut agent = false;
    let mut motion = ui::Motion::default();
    motion.reduced = std::env::var_os("REDUCE_MOTION").is_some_and(|v| !v.is_empty() && v != "0");
    while let Some(flag) = input.next() {
        match flag.as_str() {
            "--headless" => headless = true,
            "--agent" => agent = true,
            "--pulse" => mix.pulse = true,
            "--reduce-motion" => motion.reduced = true,
            "--duration" => mix.seconds = input.next().context("missing seconds")?.parse()?,
            "--mix" => {
                let file = input.next().context("missing audio path")?;
                ensure!(
                    !file.is_empty() && !file.starts_with("--"),
                    "expected an audio path"
                );
                mix.files.push(std::path::absolute(file)?);
            }
            _ => args.push(flag),
        }
    }
    mix.validate()?;
    let mut tracks = mix.load_tracks()?;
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
            let _player = audio::start(std::iter::once((&mix, false)), &tracks)?;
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
                motion.update(first == 0 && mix.pulse);
                let key = (first, size()?);
                if first == 0 || last != Some(key) {
                    last = Some(key);
                    ui::draw(
                        if args.len() == 2 { &tiles } else { &tiles[..1] },
                        size()?,
                        sec * 1.57,
                        None,
                        &motion,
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
        !store.stopped(a)
            && a.due.signed_duration_since(now) > -TimeDelta::seconds(a.mix.seconds.into())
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
    if resume {
        ensure!(
            args.len() == 1 && mix.files.is_empty(),
            "resume uses the saved tracks"
        );
        match alarms[0].mix.load_tracks() {
            Ok(saved) => tracks = saved,
            Err(_) => {
                eprintln!("Saved track unavailable, using built-in audio");
                for alarm in &mut alarms {
                    alarm.mix.files.clear();
                    if alarm.mix.validate().is_err() {
                        alarm.mix.gain[..4].fill(100);
                    }
                }
            }
        }
        if mix.pulse {
            for alarm in &mut alarms {
                alarm.mix.pulse = true;
            }
        }
    } else {
        let batch: ui::Batch = if args.is_empty() {
            let Some((times, opt)) = ui::setup(agent, mix, &tracks, motion.reduced)? else {
                return Ok(());
            };
            agent = opt;
            times
        } else {
            ensure!(args.len() <= 20, "maximum 20 alarms");
            args.into_iter().map(|t| (t, mix.clone())).collect()
        };
        let now = Local::now();
        for (t, settings) in batch {
            alarms.push(Alarm::new(next(&now, &t)?, t == "10:00", agent, settings));
        }
        alarms.sort_by_key(|a| a.due);
        store.save(&alarms)?;
    }
    run(store, alarms, headless, motion, tracks)
}

fn minutes(left: i64) -> u64 {
    (left.max(0) as u64).div_ceil(60000)
}
fn run(
    store: Store,
    mut alarms: Vec<Alarm>,
    headless: bool,
    mut motion: ui::Motion,
    tracks: audio::Tracks,
) -> Result<()> {
    let mut focus = None;
    let mut player = None;
    let mut playing = vec![];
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
                && now.signed_duration_since(a.due) < TimeDelta::seconds(a.mix.seconds.into())
                && !started
                    .get(&a.id)
                    .is_some_and(|t: &Instant| t.elapsed().as_secs() >= u64::from(a.mix.seconds));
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
        let active: Vec<_> = alarms
            .iter()
            .zip(&values)
            .filter_map(|(a, &v)| (v == 0).then_some(a))
            .collect();
        motion.update(active.iter().any(|a| a.mix.pulse));
        let ids: Vec<_> = active.iter().map(|a| a.id.clone()).collect();
        if ids != playing {
            player = None;
            playing = ids;
        }
        if ringing && player.is_none() && Instant::now() >= retry {
            match audio::start(active.iter().map(|a| (&a.mix, a.ten)), &tracks) {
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
                &motion,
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
