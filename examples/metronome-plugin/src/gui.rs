use crate::plugin_header::Header;
use aviutl2::config::translate as tr;
use aviutl2_cpui::cpui::{self, Style, Ui};
use std::{collections::VecDeque, time::Instant};

const MAX_TAP_INTERVAL_SECS: f64 = 3.0;
const MAX_INTERVALS: usize = 8;

static CURRENT_BPM: std::sync::Mutex<f64> = std::sync::Mutex::new(0.0);
pub(crate) fn update_current_bpm() {
    if let Some(bpm) = get_current_bpm_from_host()
        && let Ok(mut lock) = CURRENT_BPM.lock()
    {
        *lock = bpm;
    }
}

pub(crate) struct MetronomeApp {
    header: Header,
    editing: bool,
    bpm_text_input: String,
    state: State,
}

enum State {
    Idle,
    Tapping {
        last_tap: Instant,
        tap_intervals: VecDeque<f64>,
        estimated_bpm: Option<f64>,
    },
    Dirty {
        bpm: f64,
    },
}

impl MetronomeApp {
    pub(crate) fn new() -> Self {
        Self {
            header: Header::new(),
            editing: false,
            bpm_text_input: String::new(),
            state: State::Idle,
        }
    }

    fn bpm(&self) -> Option<f64> {
        match &self.state {
            State::Idle => CURRENT_BPM.lock().ok().map(|l| *l).filter(|&bpm| bpm > 0.0),
            State::Tapping { .. } => None,
            State::Dirty { bpm } => Some(*bpm),
        }
    }
}

impl cpui::App for MetronomeApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let State::Tapping {
            last_tap,
            estimated_bpm,
            ..
        } = self.state
        {
            if last_tap.elapsed().as_secs_f64() > MAX_TAP_INTERVAL_SECS {
                self.state = match estimated_bpm {
                    Some(bpm) => State::Dirty { bpm },
                    None => State::Idle,
                };
            } else {
                ui.request_repaint();
            }
        }
        ui.container(Style::column().fill().p(8).gap(6))
            .children(|ui| {
                self.header.show(
                    ui,
                    &tr("Rusty Metronome Plugin"),
                    &tr("BPMを合わせるタップボタンとメトロノームのエフェクトを提供します。"),
                );
                ui.row().w_fill().items_center().gap(4).children(|ui| {
                    if let State::Tapping { estimated_bpm, .. } = self.state {
                        if let Some(bpm) = estimated_bpm {
                            ui.text(format_args!("{bpm:.2}")).w_fill();
                        } else {
                            ui.text("—").w_fill();
                        }
                    } else {
                        if !self.editing
                            && let Some(bpm) = self.bpm()
                        {
                            self.bpm_text_input = format!("{bpm:.2}");
                        }
                        let input = ui.text_input(&mut self.bpm_text_input).w_fill().response();
                        self.editing = input.focused();
                        if input.lost_focus() || input.submitted() {
                            self.apply_bpm_input();
                        }
                    }
                    ui.text(tr("BPM"));
                });
                let label = match self.state {
                    State::Tapping { .. } => tr("Tap"),
                    State::Dirty { .. } => tr("Reset"),
                    State::Idle => tr("Start"),
                };
                let tap = ui
                    .button(label)
                    .primary()
                    .w_fill()
                    .large()
                    .tooltip(tr("Spaceキーでもタップできます"))
                    .clicked();
                if tap || ui.key_pressed(cpui::Key::Space) {
                    self.register_tap();
                }
                let bpm = self.bpm();
                ui.row().w_fill().gap(4).children(|ui| {
                    if ui
                        .button(tr("÷ 2"))
                        .w_fill()
                        .disabled(bpm.is_none())
                        .clicked()
                        && let Some(bpm) = bpm
                    {
                        self.state = State::Dirty { bpm: bpm / 2.0 };
                    }
                    if ui.button(tr("リセット")).w_fill().clicked() {
                        self.state = State::Idle;
                    }
                    if ui
                        .button(tr("× 2"))
                        .w_fill()
                        .disabled(bpm.is_none())
                        .clicked()
                        && let Some(bpm) = bpm
                    {
                        self.state = State::Dirty { bpm: bpm * 2.0 };
                    }
                });
                let disabled = self.bpm().is_none();
                if ui
                    .button(tr("0:00を基準に反映"))
                    .w_fill()
                    .disabled(disabled)
                    .tooltip(tr("プロジェクトの最初のテンポを変更します。"))
                    .clicked()
                {
                    self.apply_bpm_to_origin();
                }
                if ui
                    .button(tr("現在のテンポに反映"))
                    .w_fill()
                    .disabled(disabled)
                    .tooltip(tr(
                        "現在位置のテンポを変更します。オフセットは変更されません。",
                    ))
                    .clicked()
                {
                    self.apply_bpm_to_origin_of_current();
                }
                if ui
                    .button(tr("現在位置を基準に変更"))
                    .w_fill()
                    .disabled(disabled)
                    .tooltip(tr(concat!(
                        "現在位置のテンポを変更します。",
                        "オフセットは現在のフレームに移動されます。"
                    )))
                    .clicked()
                {
                    self.apply_bpm_to_current();
                }
                if ui
                    .button(tr("現在位置に新しく追加"))
                    .w_fill()
                    .disabled(disabled)
                    .tooltip(tr("現在位置に新しいテンポを追加します。"))
                    .clicked()
                {
                    self.add_bpm_at_current_position();
                }
            });
    }
}

impl MetronomeApp {
    fn register_tap(&mut self) {
        match &mut self.state {
            State::Idle => {
                self.state = State::Tapping {
                    last_tap: Instant::now(),
                    tap_intervals: VecDeque::new(),
                    estimated_bpm: None,
                };
            }
            State::Tapping {
                last_tap,
                tap_intervals,
                estimated_bpm: _,
            } => {
                let now = Instant::now();
                let delta = now.duration_since(*last_tap).as_secs_f64();
                tap_intervals.push_back(delta);
                while tap_intervals.len() > MAX_INTERVALS {
                    tap_intervals.pop_front();
                }
                let avg = tap_intervals.iter().copied().sum::<f64>() / (tap_intervals.len() as f64);
                if avg > 0.0 {
                    self.state = State::Tapping {
                        last_tap: now,
                        tap_intervals: tap_intervals.clone(),
                        estimated_bpm: Some(60.0 / avg),
                    };
                }
            }
            State::Dirty { .. } => {
                self.state = State::Idle;
            }
        }
    }

    fn apply_bpm_input(&mut self) {
        let trimmed = self.bpm_text_input.trim();
        if trimmed.is_empty() {
            self.state = State::Idle;
            return;
        }
        match trimmed.parse::<f64>() {
            Ok(value) if value.is_finite() && value > 0.0 => {
                self.state = State::Dirty { bpm: value };
            }
            _ => {
                tracing::warn!("Invalid BPM input: {}", trimmed);
            }
        }
    }

    fn apply_bpm_to_origin(&self) {
        if let Some(bpm) = self.bpm() {
            let res = crate::EDIT_HANDLE.call_edit_section(|edit| {
                let mut bpm_infos = edit.get_grid_bpm_list()?;
                bpm_infos[0].tempo = bpm as f32;
                edit.set_grid_bpm_list(&bpm_infos)
            });
            tracing::info!("Applied BPM: {:?}", res);
        }
    }

    fn apply_bpm_to_origin_of_current(&self) {
        if let Some(bpm) = self.bpm() {
            let res = crate::EDIT_HANDLE.call_edit_section(|edit| {
                let current_frame = edit.info.frame;
                let fps = *edit.info.fps.numer() as f64 / *edit.info.fps.denom() as f64;
                let current_time = current_frame as f64 / fps;
                let mut bpm_infos = edit.get_grid_bpm_list()?;
                let index = bpm_infos
                    .partition_point(|bpm| bpm.start <= current_time)
                    .saturating_sub(1);
                bpm_infos[index].tempo = bpm as f32;
                edit.set_grid_bpm_list(&bpm_infos)
            });
            tracing::info!("Applied BPM: {:?}", res);
        }
    }

    fn apply_bpm_to_current(&self) {
        if let Some(bpm) = self.bpm() {
            let res = crate::EDIT_HANDLE.call_edit_section(|edit| {
                let current_frame = edit.info.frame;
                let fps = *edit.info.fps.numer() as f64 / *edit.info.fps.denom() as f64;
                let current_time = current_frame as f64 / fps;
                let mut bpm_infos = edit.get_grid_bpm_list()?;
                let index = bpm_infos
                    .partition_point(|bpm| bpm.start <= current_time)
                    .saturating_sub(1);
                bpm_infos[index].tempo = bpm as f32;
                bpm_infos[index].offset = (current_time - bpm_infos[index].start) as f32;
                edit.set_grid_bpm_list(&bpm_infos)
            });
            tracing::info!("Applied BPM: {:?}", res);
        }
    }

    fn add_bpm_at_current_position(&self) {
        if let Some(bpm) = self.bpm() {
            let res = crate::EDIT_HANDLE.call_edit_section(|edit| {
                let current_frame = edit.info.frame;
                let fps = *edit.info.fps.numer() as f64 / *edit.info.fps.denom() as f64;
                let current_time = current_frame as f64 / fps;
                let mut bpm_infos = edit.get_grid_bpm_list()?;
                let new_bpm_info = aviutl2::generic::BpmInfo {
                    tempo: bpm as f32,
                    beat: 4,
                    start: current_time,
                    offset: 0.0,
                };
                if let Some(existing) = bpm_infos
                    .iter_mut()
                    .find(|bpm| (bpm.start - current_time).abs() < 1e-6)
                {
                    *existing = new_bpm_info;
                } else {
                    bpm_infos.push(new_bpm_info);
                }
                bpm_infos.sort_by(|a, b| a.start.total_cmp(&b.start));
                edit.set_grid_bpm_list(&bpm_infos)
            });
            tracing::info!("Added BPM: {:?}", res);
        }
    }
}

fn get_current_bpm_from_host() -> Option<f64> {
    let info = crate::EDIT_HANDLE.get_edit_info();
    let current_time = info.frame as f64 * *info.fps.denom() as f64 / *info.fps.numer() as f64;
    let mut bpm_info = crate::EDIT_HANDLE
        .call_read_section(|read| read.get_grid_bpm_list())
        .ok()?
        .ok()?;
    bpm_info.sort_by(|a, b| a.start.total_cmp(&b.start));
    let index = bpm_info.partition_point(|bpm| bpm.start <= current_time);
    if index == 0 {
        None
    } else {
        Some(bpm_info[index - 1].tempo as f64)
    }
}
