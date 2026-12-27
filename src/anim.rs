//! Короткие переходы: подсветка при наведении, переключатели, появление окон.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use iced::Animation;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Anim {
    Tab(u64),
    MainTab(&'static str),
    Rail(&'static str),
    Window(u8),
    Card(String),
    Build(u64),
    Server(String),
    Switch(u64, String),
    Page,
    Drawer,
    Modal,
    Toast,
}

#[derive(Default)]
pub struct Animations(HashMap<Anim, Animation<bool>>);

fn timed(state: bool, millis: u64) -> Animation<bool> {
    Animation::new(state).duration(Duration::from_millis(millis))
}

impl Animations {
    /// Плавно переводит элемент в новое состояние.
    pub fn set(&mut self, key: Anim, on: bool) {
        let millis = match key {
            Anim::Drawer => 180,
            Anim::Switch(..) => 140,
            _ => 120,
        };
        self.0
            .entry(key)
            .or_insert_with(|| timed(!on, millis))
            .go_mut(on, Instant::now());
    }

    /// Проигрывает появление с начала.
    pub fn appear(&mut self, key: Anim) {
        self.0
            .insert(key, timed(false, 180).go(true, Instant::now()));
    }

    /// Положение перехода от 0 до 1; `rest` — если анимации ещё не было.
    pub fn value_or(&self, key: &Anim, rest: f32) -> f32 {
        self.0
            .get(key)
            .map_or(rest, |a| a.interpolate(0.0, 1.0, Instant::now()))
    }

    pub fn value(&self, key: &Anim) -> f32 {
        self.value_or(key, 0.0)
    }

    pub fn is_running(&self) -> bool {
        let now = Instant::now();
        self.0.values().any(|a| a.is_animating(now))
    }
}
