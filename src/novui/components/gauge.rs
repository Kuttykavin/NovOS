use alloc::string::String;
use crate::novui::view::{View, ViewKind};

#[derive(Clone, Copy, PartialEq)]
pub enum GaugeStyle {
    Circular,
    Sweep,
    Linear,
}

pub struct GaugeBuilder {
    style: GaugeStyle,
    min: f64,
    max: f64,
    val: f64,
    unit: String,
    redline: Option<f64>,
    interval: Option<f64>,
    show_digital: bool,
}

impl GaugeBuilder {
    pub fn new() -> Self {
        Self {
            style: GaugeStyle::Circular,
            min: 0.0,
            max: 100.0,
            val: 0.0,
            unit: String::new(),
            redline: None,
            interval: None,
            show_digital: false,
        }
    }

    pub fn style(mut self, style: GaugeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn current_value(mut self, val: f64) -> Self {
        self.val = val;
        self
    }

    pub fn unit(mut self, label: &str) -> Self {
        self.unit = String::from(label);
        self
    }

    pub fn redline_at(mut self, val: f64) -> Self {
        self.redline = Some(val);
        self
    }

    pub fn tick_interval(mut self, interval: f64) -> Self {
        self.interval = Some(interval);
        self
    }

    pub fn show_digital_readout(mut self, show: bool) -> Self {
        self.show_digital = show;
        self
    }

    pub fn build(self) -> View {
        // Map to standard View tree
        let pct = if self.max > self.min {
            ((self.val - self.min) / (self.max - self.min) * 100.0) as u32
        } else {
            0
        };
        let danger = self.redline.map_or(101, |r| {
            if self.max > self.min {
                ((r - self.min) / (self.max - self.min) * 100.0) as u32
            } else { 101 }
        });
        
        let mut col = View::column().spacing(8).child(View::center(View::progress(pct, danger)));
        if self.show_digital {
            col = col.child(View::text(&alloc::format!("{} {}", self.val, self.unit)));
        }
        col
    }
}

pub struct RPMIndicator;
impl RPMIndicator {
    pub fn new(max_rpm: u32) -> GaugeBuilder {
        GaugeBuilder::new()
            .style(GaugeStyle::Sweep)
            .range(0.0, max_rpm as f64)
            .unit("RPM")
            .show_digital_readout(true)
    }
}

pub struct SpeedDial;
impl SpeedDial {
    pub fn new(max_speed: u32, is_metric: bool) -> GaugeBuilder {
        let unit = if is_metric { "km/h" } else { "mph" };
        GaugeBuilder::new()
            .style(GaugeStyle::Circular)
            .range(0.0, max_speed as f64)
            .unit(unit)
            .show_digital_readout(true)
    }
}

pub struct FuelGauge;
impl FuelGauge {
    pub fn new(percentage: f64) -> GaugeBuilder {
        GaugeBuilder::new()
            .style(GaugeStyle::Linear)
            .range(0.0, 100.0)
            .current_value(percentage)
            .unit("%")
            .redline_at(10.0) // Low fuel warning
    }
}
