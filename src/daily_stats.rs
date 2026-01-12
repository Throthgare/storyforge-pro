use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStats {
    pub daily_records: HashMap<NaiveDate, DayRecord>,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub total_days_written: u32,
    pub total_words_written: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayRecord {
    pub date: NaiveDate,
    pub words_written: u32,
    pub time_spent_minutes: u32,
    pub sessions: Vec<WritingSession>,
    pub goal_reached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingSession {
    pub start_time: chrono::DateTime<chrono::Utc>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    pub words_written: u32,
}

impl DailyStats {
    pub fn new() -> Self {
        Self {
            daily_records: HashMap::new(),
            current_streak: 0,
            longest_streak: 0,
            total_days_written: 0,
            total_words_written: 0,
        }
    }

    pub fn record_words(&mut self, date: NaiveDate, words: u32) {
        if words == 0 {
            return;
        }

        let record = self.daily_records.entry(date).or_insert_with(|| DayRecord {
            date,
            words_written: 0,
            time_spent_minutes: 0,
            sessions: Vec::new(),
            goal_reached: false,
        });

        record.words_written += words;
        self.total_words_written += words;

        // Update streaks
        self.update_streaks();
    }

    pub fn start_session(&mut self, date: NaiveDate) -> String {
        let session_id = format!("session_{}", Utc::now().timestamp());

        let session = WritingSession {
            start_time: Utc::now(),
            end_time: None,
            words_written: 0,
        };

        let record = self.daily_records.entry(date).or_insert_with(|| DayRecord {
            date,
            words_written: 0,
            time_spent_minutes: 0,
            sessions: Vec::new(),
            goal_reached: false,
        });

        record.sessions.push(session);
        session_id
    }

    pub fn end_session(&mut self, date: NaiveDate, session_id: &str, words: u32) {
        if let Some(record) = self.daily_records.get_mut(&date) {
            for session in &mut record.sessions {
                if session_id.contains(&session.start_time.timestamp().to_string()) {
                    session.end_time = Some(Utc::now());
                    session.words_written = words;

                    if let Some(end) = session.end_time {
                        let duration = end.signed_duration_since(session.start_time);
                        record.time_spent_minutes += duration.num_minutes() as u32;
                    }

                    break;
                }
            }
        }
    }

    pub fn get_words_for_date(&self, date: NaiveDate) -> u32 {
        self.daily_records
            .get(&date)
            .map(|r| r.words_written)
            .unwrap_or(0)
    }

    pub fn get_time_spent_for_date(&self, date: NaiveDate) -> u32 {
        self.daily_records
            .get(&date)
            .map(|r| r.time_spent_minutes)
            .unwrap_or(0)
    }

    pub fn get_sessions_for_date(&self, date: NaiveDate) -> Vec<&WritingSession> {
        self.daily_records
            .get(&date)
            .map(|r| r.sessions.iter().collect())
            .unwrap_or_default()
    }

    pub fn get_average_words_per_day(&self, days: u32) -> u32 {
        if days == 0 {
            return 0;
        }

        let today = Utc::now().date_naive();
        let mut total = 0;
        let mut count = 0;

        for i in 0..days {
            let date = today - chrono::Duration::days(i as i64);
            total += self.get_words_for_date(date);
            count += 1;
        }

        if count > 0 {
            total / count
        } else {
            0
        }
    }

    pub fn get_average_words_per_session(&self, days: u32) -> u32 {
        let today = Utc::now().date_naive();
        let mut total_words = 0;
        let mut total_sessions = 0;

        for i in 0..days {
            let date = today - chrono::Duration::days(i as i64);
            if let Some(record) = self.daily_records.get(&date) {
                total_words += record.words_written;
                total_sessions += record.sessions.len() as u32;
            }
        }

        if total_sessions > 0 {
            total_words / total_sessions
        } else {
            0
        }
    }

    pub fn get_total_time_spent(&self) -> u32 {
        self.daily_records
            .values()
            .map(|r| r.time_spent_minutes)
            .sum()
    }

    pub fn get_average_session_length(&self) -> u32 {
        let total_sessions: u32 = self
            .daily_records
            .values()
            .map(|r| r.sessions.len() as u32)
            .sum();

        if total_sessions > 0 {
            self.get_total_time_spent() / total_sessions
        } else {
            0
        }
    }

    pub fn set_goal_reached(&mut self, date: NaiveDate, reached: bool) {
        if let Some(record) = self.daily_records.get_mut(&date) {
            record.goal_reached = reached;
        }
    }

    pub fn is_goal_reached(&self, date: NaiveDate, goal: u32) -> bool {
        self.get_words_for_date(date) >= goal
    }

    pub fn get_goal_progress(&self, date: NaiveDate, goal: u32) -> f64 {
        if goal == 0 {
            return 1.0;
        }

        let words = self.get_words_for_date(date);
        (words as f64 / goal as f64).min(1.0)
    }

    pub fn get_days_this_week(&self) -> u32 {
        let today = Utc::now().date_naive();
        let weekday_num = today.format("%u").to_string().parse::<i32>().unwrap() - 1;
        let week_start = today - chrono::Duration::days(weekday_num as i64);

        let mut days = 0;
        for i in 0..7 {
            let date = week_start + chrono::Duration::days(i);
            if self.daily_records.contains_key(&date) {
                days += 1;
            }
        }

        days
    }

    pub fn get_words_this_week(&self) -> u32 {
        let today = Utc::now().date_naive();
        let weekday_num = today.format("%u").to_string().parse::<i32>().unwrap() - 1;
        let week_start = today - chrono::Duration::days(weekday_num as i64);

        let mut total = 0;
        for i in 0..7 {
            let date = week_start + chrono::Duration::days(i);
            total += self.get_words_for_date(date);
        }

        total
    }

    pub fn get_words_this_month(&self) -> u32 {
        let today = Utc::now().date_naive();
        let year = today.format("%Y").to_string().parse::<i32>().unwrap();
        let month = today.format("%m").to_string().parse::<u32>().unwrap();
        let month_start = NaiveDate::from_ymd_opt(year, month, 1).unwrap();

        let mut total = 0;
        let mut date = month_start;
        while date <= today {
            total += self.get_words_for_date(date);
            date += chrono::Duration::days(1);
        }

        total
    }

    pub fn get_best_day(&self) -> Option<NaiveDate> {
        self.daily_records
            .iter()
            .max_by_key(|(_, r)| r.words_written)
            .map(|(date, _)| *date)
    }

    pub fn get_best_word_count(&self) -> u32 {
        self.daily_records
            .values()
            .map(|r| r.words_written)
            .max()
            .unwrap_or(0)
    }

    pub fn update_streaks(&mut self) {
        let today = Utc::now().date_naive();
        let mut current_streak = 0;
        let mut date = today;

        // Calculate current streak
        while self.daily_records.contains_key(&date) {
            current_streak += 1;
            date -= chrono::Duration::days(1);
        }

        self.current_streak = current_streak;

        // Update longest streak
        self.longest_streak = self.longest_streak.max(current_streak);

        // Update total days written
        self.total_days_written = self.daily_records.len() as u32;
    }

    pub fn get_weekly_summary(&self) -> WeeklySummary {
        WeeklySummary {
            days_written: self.get_days_this_week(),
            total_words: self.get_words_this_week(),
            average_words: self.get_average_words_per_day(7),
            current_streak: self.current_streak,
        }
    }

    pub fn get_monthly_summary(&self) -> MonthlySummary {
        MonthlySummary {
            days_written: self.total_days_written,
            total_words: self.get_words_this_month(),
            average_words: self.get_average_words_per_day(30),
            total_time_minutes: self.get_total_time_spent(),
            average_session_length: self.get_average_session_length(),
        }
    }

    pub fn export_to_csv(&self) -> String {
        let mut csv = String::new();
        csv.push_str("Date,Words Written,Time Spent (minutes),Sessions,Goal Reached\n");

        let mut dates: Vec<_> = self.daily_records.keys().cloned().collect();
        dates.sort();

        for date in dates {
            if let Some(record) = self.daily_records.get(&date) {
                csv.push_str(&format!(
                    "{},{},{},{},{}\n",
                    date,
                    record.words_written,
                    record.time_spent_minutes,
                    record.sessions.len(),
                    record.goal_reached
                ));
            }
        }

        csv
    }

    pub fn clear_old_data(&mut self, days: u32) {
        let cutoff_date = Utc::now().date_naive() - chrono::Duration::days(days as i64);
        self.daily_records.retain(|date, _| *date >= cutoff_date);
        self.update_streaks();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklySummary {
    pub days_written: u32,
    pub total_words: u32,
    pub average_words: u32,
    pub current_streak: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlySummary {
    pub days_written: u32,
    pub total_words: u32,
    pub average_words: u32,
    pub total_time_minutes: u32,
    pub average_session_length: u32,
}

impl Default for DailyStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_stats_creation() {
        let stats = DailyStats::new();
        assert_eq!(stats.current_streak, 0);
        assert_eq!(stats.total_words_written, 0);
    }

    #[test]
    fn test_record_words() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();
        stats.record_words(today, 100);
        assert_eq!(stats.get_words_for_date(today), 100);
        assert_eq!(stats.total_words_written, 100);
    }

    #[test]
    fn test_session_tracking() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();
        let session_id = stats.start_session(today);
        assert!(!session_id.is_empty());

        stats.end_session(today, &session_id, 50);
        assert_eq!(stats.get_words_for_date(today), 50);
    }

    #[test]
    fn test_streak_calculation() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();

        stats.record_words(today, 100);
        stats.record_words(today - chrono::Duration::days(1), 100);
        stats.record_words(today - chrono::Duration::days(2), 100);

        stats.update_streaks();
        assert_eq!(stats.current_streak, 3);
    }

    #[test]
    fn test_average_calculation() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();

        stats.record_words(today, 100);
        stats.record_words(today - chrono::Duration::days(1), 200);

        let avg = stats.get_average_words_per_day(7);
        assert_eq!(avg, 150);
    }

    #[test]
    fn test_goal_progress() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();

        stats.record_words(today, 1000);
        let progress = stats.get_goal_progress(today, 2000);
        assert_eq!(progress, 0.5);
    }

    #[test]
    fn test_csv_export() {
        let mut stats = DailyStats::new();
        let today = Utc::now().date_naive();
        stats.record_words(today, 100);

        let csv = stats.export_to_csv();
        assert!(csv.contains("Date,Words Written"));
        assert!(csv.contains(&today.to_string()));
    }
}
