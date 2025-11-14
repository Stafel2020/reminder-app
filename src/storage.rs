//! # Storage Module
//!
//! Handles persistence of application state including timers and daily tasks.
//! Uses TOML format for serialization and provides automatic reset of completed dailies.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use smol::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt},
};
use time::UtcDateTime;

use crate::{
    components::dailies::{Daily, DailyState},
    timer::Timer,
};

/// Represents the complete application state that can be saved to and loaded from disk.
/// Contains all timers and daily tasks with their current states.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct SaveState {
    timers: Vec<Timer>,
    dailies: Vec<Daily>,
}

impl SaveState {
    /// Creates a new SaveState by loading from file and resetting completed dailies if a new day has started.
    /// Automatically saves the updated state if any dailies were reset.
    pub async fn new() -> Self {
        let mut state = Self::read_from_file().await;

        let mut needs_update = false;
        state.dailies.iter_mut().for_each(|daily| {
            if let DailyState::Finished(date) = daily.state()
                && date.day() != UtcDateTime::now().day()
            {
                needs_update = true;
                daily.set_state(DailyState::Unfinished);
            }
        });

        if needs_update {
            state.clone().save_to_file().await;
        }

        state
    }

    /// Creates a SaveState from raw timer and daily vectors.
    pub fn from_raw(timers: Vec<Timer>, dailies: Vec<Daily>) -> Self {
        Self { timers, dailies }
    }

    /// Returns a reference to the vector of timers.
    pub fn timers(&self) -> &Vec<Timer> {
        &self.timers
    }

    /// Returns a reference to the vector of daily tasks.
    pub fn dailies(&self) -> &Vec<Daily> {
        &self.dailies
    }

    /// Reads the application state from the "remider-app.toml" file.
    /// If the file doesn't exist, creates default timers and dailies and saves them.
    /// Returns the deserialized SaveState or default if parsing fails.
    async fn read_from_file() -> Self {
        let mut file = match File::open("remider-app.toml").await {
            Ok(file) => file,
            Err(_) => {
                // Default timers for the application
                let timers = vec![
                    Timer::new("Схемы".to_string(), Duration::from_secs(14400)),
                    Timer::new("Сутенерство".to_string(), Duration::from_secs(7200)),
                    Timer::new("Угон авто".to_string(), Duration::from_secs(7200)),
                    Timer::new("Организация".to_string(), Duration::from_secs(7200)),
                    Timer::new("Задание клуба".to_string(), Duration::from_secs(7200)),
                    Timer::new("Фарм контрабанды".to_string(), Duration::from_secs(10 * 60)),
                    Timer::new("Фарм почты".to_string(), Duration::from_secs(600)),
                ];

                // Default daily tasks
                let dailies = vec![
                    // Club meetings
                    Daily::new(
                        "Собрание Merryweather".to_string(),
                        "Собрания клубов".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Собрание Rednecks".to_string(),
                        "Собрания клубов".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Собрание Car Meet".to_string(),
                        "Собрания клубов".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Собрание байкеров".to_string(),
                        "Собрания клубов".to_string(),
                        None,
                    ),
                    // Daily BP tasks
                    Daily::new(
                        "3 часа в онлайне".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Нули в казино".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "25 действий на стройке".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "25 действий в порту".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "25 действий в шахте".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "3 победы в Дэнс Баттлах".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Заказ материалов для бизнеса вручную".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "20 подходов в тренажерном зале".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Успешная тренировка в тире".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "10 посылок на почте".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Арендовать киностудию".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Купить лотерейный билет".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Выиграть гонку в картинге".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "10 действий на ферме".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Потушить 25 \"огоньков\" пожарным".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Выкопать 1 сокровище".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Проехать 1 уличную гонку".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Выполнить 15 заказов дальнобойщиком в порт".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Два раза оплатить смену внешности у хирурга в EMS".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Добавить 5 видео в кинотеатре".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Выиграть 5 игр в тренировочном комплексе со ставкой от 100$".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Выиграть 3 любых игры на арене со ставкой от 100$".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "2 круга на любом маршруте автобусника".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "5 раз снять 100% шкуру с животных".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    Daily::new(
                        "Поймать золотую рыбку".to_string(),
                        "Ежедневные задания BP".to_string(),
                        None,
                    ),
                    // Faction BP tasks
                    Daily::new(
                        "7 закрашенных граффити".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для крайма".to_string()),
                    ),
                    Daily::new(
                        "Сдать 5 контрабанды".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для крайма".to_string()),
                    ),
                    Daily::new(
                        "Участие в каптах/бизварах".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для крайма".to_string()),
                    ),
                    Daily::new(
                        "Сдать Хаммер с ВЗХ".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для крайма".to_string()),
                    ),
                    Daily::new(
                        "Взломать 15 замков на ограбах домов или автоугонах".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для крайма".to_string()),
                    ),
                    Daily::new(
                        "5 выданных медкарт в EMS".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Закрыть 15 вызовов в EMS".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Отредактировать 40 объявлений в WN".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Закрыть 5 кодов в силовых структурах".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Поставить на учет 2 автомобиля".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Произвести 1 арест в КПЗ".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                    Daily::new(
                        "Выкупить двух человек из КПЗ".to_string(),
                        "Фракционные задания BP".to_string(),
                        Some("Для госв".to_string()),
                    ),
                ];

                Self { timers, dailies }.save_to_file().await;

                File::open("remider-app.toml").await.unwrap()
            }
        };

        let mut contents = String::new();

        file.read_to_string(&mut contents).await.unwrap();

        match toml::from_str(&contents) {
            Ok(data) => data,
            Err(_) => {
                File::create("remider-app.toml")
                    .await
                    .unwrap()
                    .write_all(&[])
                    .await
                    .unwrap();

                Self::default()
            }
        }
    }

    /// Saves the current SaveState to the "remider-app.toml" file in TOML format.
    pub async fn save_to_file(self) {
        let str = toml::to_string(&self).unwrap();

        let mut file = File::create("remider-app.toml").await.unwrap();
        file.write_all(str.as_bytes()).await.unwrap();
    }
}
