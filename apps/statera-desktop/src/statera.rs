//! Statera's native GPUI Distribution Lab. Statistical calculations live in the core crate.
use std::rc::Rc;

use gpui::{
    AnyElement, App, Application, Bounds, Context, Decorations, MouseButton, PathBuilder, Pixels,
    Render, TextRun, Window, WindowBounds, WindowOptions, canvas, div, point, prelude::*, px, rgb,
    size,
};
use statera_core::distributions::{DistributionSpec, PlotSample};
use statera_core::probability;
use statera_core::simulation::{RunningMean, running_mean};
use statera_core::statistics::{histogram, summarize};

use crate::{
    icons::{self, UiIcon},
    theme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Normal,
    Uniform,
    Binomial,
    Poisson,
}
impl Kind {
    const ALL: [Self; 4] = [Self::Normal, Self::Uniform, Self::Binomial, Self::Poisson];
    fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Uniform => "Uniform",
            Self::Binomial => "Binomial",
            Self::Poisson => "Poisson",
        }
    }
    fn default_spec(self) -> DistributionSpec {
        match self {
            Self::Normal => DistributionSpec::Normal {
                mean: 0.0,
                std_dev: 1.0,
            },
            Self::Uniform => DistributionSpec::Uniform {
                lower: -2.0,
                upper: 2.0,
            },
            Self::Binomial => DistributionSpec::Binomial {
                trials: 12,
                probability: 0.5,
            },
            Self::Poisson => DistributionSpec::Poisson { lambda: 4.0 },
        }
    }
    fn formula(self) -> &'static str {
        match self {
            Self::Normal => "f(x) = exp(−(x−μ)² / 2σ²) / (σ√2π)",
            Self::Uniform => "f(x) = 1 / (b−a),  a ≤ x ≤ b",
            Self::Binomial => "P(X=k) = C(n,k) pᵏ (1−p)ⁿ⁻ᵏ",
            Self::Poisson => "P(X=k) = exp(−λ) λᵏ / k!",
        }
    }
}

#[derive(Clone, Copy)]
enum Parameter {
    First,
    Second,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Workspace {
    Overview,
    Probability,
    Distribution,
    Analysis,
    Simulation,
}
impl Workspace {
    const ALL: [Self; 5] = [
        Self::Overview,
        Self::Probability,
        Self::Distribution,
        Self::Analysis,
        Self::Simulation,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Probability => "Probability",
            Self::Distribution => "Distribution Lab",
            Self::Analysis => "Statistical Analysis",
            Self::Simulation => "Simulation Lab",
        }
    }
}

struct Lab {
    workspace: Workspace,
    kind: Kind,
    spec: DistributionSpec,
    plot: Rc<Vec<PlotSample>>,
    x_range: (f64, f64),
    interval: (f64, f64),
    seed: u64,
    sample_message: String,
    error: Option<String>,
    menu_open: bool,
    bayes_inputs: [f64; 3],
    data: Rc<Vec<f64>>,
    histogram_plot: Rc<Vec<PlotSample>>,
    histogram_range: (f64, f64),
    simulation: Rc<Vec<RunningMean>>,
    simulation_count: usize,
}

#[derive(Clone, Copy)]
struct ChartStyle {
    range: (f64, f64),
    cdf: bool,
    discrete: bool,
    palette: theme::Palette,
}

impl Lab {
    fn new() -> Self {
        let mut this = Self {
            workspace: Workspace::Distribution,
            kind: Kind::Normal,
            spec: Kind::Normal.default_spec(),
            plot: Rc::new(Vec::new()),
            x_range: (-4.0, 4.0),
            interval: (-1.0, 1.0),
            seed: 42,
            sample_message: String::new(),
            error: None,
            menu_open: false,
            bayes_inputs: [0.01, 0.99, 0.05],
            data: Rc::new(Vec::new()),
            histogram_plot: Rc::new(Vec::new()),
            histogram_range: (-4.0, 4.0),
            simulation: Rc::new(Vec::new()),
            simulation_count: 1000,
        };
        this.refresh_plot();
        this.refresh_dataset();
        this.refresh_simulation();
        this
    }
    fn range(spec: DistributionSpec) -> (f64, f64) {
        match spec {
            DistributionSpec::Normal { mean, std_dev } => {
                (mean - 4.0 * std_dev, mean + 4.0 * std_dev)
            }
            DistributionSpec::Uniform { lower, upper } => {
                let pad = (upper - lower) * 0.2;
                (lower - pad, upper + pad)
            }
            DistributionSpec::Binomial { trials, .. } => (-0.5, trials as f64 + 0.5),
            DistributionSpec::Poisson { lambda } => {
                (-0.5, (lambda + 5.0 * lambda.sqrt()).ceil().max(6.0) + 0.5)
            }
        }
    }
    fn refresh_plot(&mut self) {
        self.x_range = Self::range(self.spec);
        match self.spec.plot_samples(
            self.x_range.0,
            self.x_range.1,
            if self.spec.is_discrete() { 256 } else { 512 },
        ) {
            Ok(samples) => {
                self.plot = Rc::new(samples);
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    fn refresh_dataset(&mut self) {
        match self.spec.sample_seeded(1000, self.seed) {
            Ok(values) => match histogram(&values, 20) {
                Ok(bins) => {
                    self.histogram_range = (bins[0].lower, bins.last().unwrap().upper);
                    self.histogram_plot = Rc::new(
                        bins.iter()
                            .map(|bin| PlotSample {
                                x: (bin.lower + bin.upper) / 2.0,
                                density_or_mass: bin.count as f64,
                                cdf: 0.0,
                            })
                            .collect(),
                    );
                    self.data = Rc::new(values);
                    self.error = None;
                }
                Err(error) => self.error = Some(error.to_string()),
            },
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    fn refresh_simulation(&mut self) {
        match running_mean(self.spec, self.simulation_count, self.seed) {
            Ok(values) => {
                self.simulation = Rc::new(values);
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    fn select(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.kind = kind;
        self.spec = kind.default_spec();
        self.interval = match kind {
            Kind::Binomial | Kind::Poisson => (2.0, 6.0),
            _ => (-1.0, 1.0),
        };
        self.sample_message.clear();
        self.refresh_plot();
        self.refresh_dataset();
        self.refresh_simulation();
        cx.notify();
    }
    fn change_parameter(&mut self, parameter: Parameter, direction: f64, cx: &mut Context<Self>) {
        let next = match self.spec {
            DistributionSpec::Normal { mean, std_dev } => DistributionSpec::Normal {
                mean: mean
                    + if matches!(parameter, Parameter::First) {
                        direction * 0.25
                    } else {
                        0.0
                    },
                std_dev: std_dev
                    + if matches!(parameter, Parameter::Second) {
                        direction * 0.1
                    } else {
                        0.0
                    },
            },
            DistributionSpec::Uniform { lower, upper } => DistributionSpec::Uniform {
                lower: lower
                    + if matches!(parameter, Parameter::First) {
                        direction * 0.25
                    } else {
                        0.0
                    },
                upper: upper
                    + if matches!(parameter, Parameter::Second) {
                        direction * 0.25
                    } else {
                        0.0
                    },
            },
            DistributionSpec::Binomial {
                trials,
                probability,
            } => DistributionSpec::Binomial {
                trials: if matches!(parameter, Parameter::First) {
                    trials.saturating_add_signed(direction as i64).min(200)
                } else {
                    trials
                },
                probability: probability
                    + if matches!(parameter, Parameter::Second) {
                        direction * 0.05
                    } else {
                        0.0
                    },
            },
            DistributionSpec::Poisson { lambda } => DistributionSpec::Poisson {
                lambda: lambda + direction * 0.25,
            },
        };
        if next.validate().is_ok() {
            self.spec = next;
            self.refresh_plot();
            self.refresh_dataset();
            self.refresh_simulation();
            self.sample_message.clear();
        } else {
            self.error = Some("Parameter outside the valid range".into());
        }
        cx.notify();
    }
    fn change_interval(&mut self, lower: bool, direction: f64, cx: &mut Context<Self>) {
        let step = if self.spec.is_discrete() { 1.0 } else { 0.25 };
        let mut candidate = self.interval;
        if lower {
            candidate.0 += direction * step;
        } else {
            candidate.1 += direction * step;
        }
        if candidate.0 <= candidate.1 {
            self.interval = candidate;
            self.error = None;
        } else {
            self.error = Some("Interval lower bound must not exceed upper bound".into());
        }
        cx.notify();
    }
    fn adjust_bayes(&mut self, index: usize, direction: f64, cx: &mut Context<Self>) {
        self.bayes_inputs[index] = (self.bayes_inputs[index] + direction * 0.01).clamp(0.0, 1.0);
        cx.notify();
    }
    fn redraw_data(&mut self, cx: &mut Context<Self>) {
        self.seed = self.seed.wrapping_add(1);
        self.refresh_dataset();
        cx.notify();
    }
    fn redraw_simulation(&mut self, cx: &mut Context<Self>) {
        self.seed = self.seed.wrapping_add(1);
        self.refresh_simulation();
        cx.notify();
    }
    fn draw_running_mean(
        values: &Rc<Vec<RunningMean>>,
        expected: f64,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        palette: theme::Palette,
    ) {
        if values.len() < 2 {
            return;
        }
        let width: f32 = bounds.size.width.into();
        let height: f32 = bounds.size.height.into();
        if width < 70.0 || height < 70.0 {
            return;
        }
        let (mut low, mut high) = (expected, expected);
        for value in values.iter() {
            low = low.min(value.estimate);
            high = high.max(value.estimate);
        }
        let pad = ((high - low) * 0.12).max(0.1);
        low -= pad;
        high += pad;
        let screen = |index: usize, y: f64| {
            point(
                bounds.origin.x
                    + px(30.0
                        + (index.saturating_sub(1) as f32 / (values.len() - 1) as f32)
                            * (width - 60.0)),
                bounds.origin.y
                    + px(height - 30.0 - ((y - low) / (high - low)) as f32 * (height - 60.0)),
            )
        };
        let mut reference = PathBuilder::stroke(px(1.));
        reference.move_to(screen(1, expected));
        reference.line_to(screen(values.len(), expected));
        if let Ok(path) = reference.build() {
            window.paint_path(path, rgb(palette.chart_comparison));
        }
        let mut curve = PathBuilder::stroke(px(2.));
        for (index, value) in values.iter().enumerate() {
            let at = screen(value.count, value.estimate);
            if index == 0 {
                curve.move_to(at);
            } else {
                curve.line_to(at);
            }
        }
        if let Ok(path) = curve.build() {
            window.paint_path(path, rgb(palette.chart_primary));
        }
    }
    fn draw_chart(
        samples: &Rc<Vec<PlotSample>>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
        style: ChartStyle,
    ) {
        let ChartStyle {
            range,
            cdf,
            discrete,
            palette,
        } = style;
        if samples.is_empty() {
            return;
        }
        let width: f32 = bounds.size.width.into();
        let height: f32 = bounds.size.height.into();
        if width < 20.0 || height < 20.0 {
            return;
        }
        let margin = 30.0f32;
        let plot_w = width - margin * 2.0;
        let plot_h = height - margin * 2.0;
        let max_y = if cdf {
            1.0
        } else {
            samples.iter().fold(0.0f64, |m, p| m.max(p.density_or_mass)) * 1.15
        };
        if !max_y.is_finite() || max_y <= 0.0 {
            return;
        }
        let screen = |x: f64, y: f64| {
            point(
                bounds.origin.x
                    + px(margin + ((x - range.0) / (range.1 - range.0)) as f32 * plot_w),
                bounds.origin.y + px(height - margin - (y / max_y) as f32 * plot_h),
            )
        };
        for i in 0..=4 {
            let y = height - margin - i as f32 * plot_h / 4.0;
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(point(bounds.origin.x + px(margin), bounds.origin.y + px(y)));
            path.line_to(point(
                bounds.origin.x + px(width - margin),
                bounds.origin.y + px(y),
            ));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(palette.chart_grid));
            }
            let x = margin + i as f32 * plot_w / 4.0;
            let mut vertical = PathBuilder::stroke(px(1.));
            vertical.move_to(point(bounds.origin.x + px(x), bounds.origin.y + px(margin)));
            vertical.line_to(point(
                bounds.origin.x + px(x),
                bounds.origin.y + px(height - margin),
            ));
            if let Ok(path) = vertical.build() {
                window.paint_path(path, rgb(palette.chart_grid));
            }
            let label = format!("{:.1}", range.0 + (range.1 - range.0) * i as f64 / 4.0);
            let run = TextRun {
                len: label.len(),
                font: gpui::font("Arial"),
                color: rgb(palette.text_muted).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window
                .text_system()
                .shape_line(label.into(), px(10.), &[run], None);
            let _ = line.paint(
                point(
                    bounds.origin.x + px(x - 9.0),
                    bounds.origin.y + px(height - margin + 4.0),
                ),
                px(12.),
                window,
                cx,
            );
        }
        let mut axis = PathBuilder::stroke(px(1.));
        axis.move_to(screen(range.0, 0.0));
        axis.line_to(screen(range.1, 0.0));
        if let Ok(path) = axis.build() {
            window.paint_path(path, rgb(palette.chart_axis));
        }
        if discrete && !cdf {
            for sample in samples.iter() {
                let mut bar = PathBuilder::stroke(px((plot_w / (samples.len().max(1) as f32)
                    * 0.58)
                    .clamp(2.0, 24.0)));
                bar.move_to(screen(sample.x, 0.0));
                bar.line_to(screen(sample.x, sample.density_or_mass));
                if let Ok(path) = bar.build() {
                    window.paint_path(path, rgb(palette.chart_primary));
                }
            }
        } else if discrete {
            let mut curve = PathBuilder::stroke(px(2.));
            let mut previous = 0.0;
            curve.move_to(screen(range.0, previous));
            for sample in samples.iter() {
                curve.line_to(screen(sample.x, previous));
                curve.line_to(screen(sample.x, sample.cdf));
                previous = sample.cdf;
            }
            curve.line_to(screen(range.1, previous));
            if let Ok(path) = curve.build() {
                window.paint_path(path, rgb(palette.chart_secondary));
            }
        } else {
            let mut curve = PathBuilder::stroke(px(2.));
            for (index, sample) in samples.iter().enumerate() {
                let p = screen(
                    sample.x,
                    if cdf {
                        sample.cdf
                    } else {
                        sample.density_or_mass
                    },
                );
                if index == 0 {
                    curve.move_to(p);
                } else {
                    curve.line_to(p);
                }
            }
            if let Ok(path) = curve.build() {
                window.paint_path(
                    path,
                    rgb(if cdf {
                        palette.chart_secondary
                    } else {
                        palette.chart_primary
                    }),
                );
            }
        }
    }
    fn overview_view(&self, palette: theme::Palette, cx: &mut Context<Self>) -> AnyElement {
        let sample = summarize(&self.data).ok();
        let estimated = sample.map_or("—".to_string(), |value| format!("{:.4}", value.mean));
        let theoretical = self.spec.mean().unwrap_or(f64::NAN);
        let mut view = div()
            .flex_1()
            .h_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Overview"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("Probability · Statistics · Simulation"),
            )
            .child(
                div()
                    .pt_4()
                    .text_sm()
                    .child(format!("Current model: {}", self.kind.label())),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Theoretical mean: {theoretical:.4}")),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Sample mean (n={}): {estimated}", self.data.len())),
            )
            .child(div().text_sm().child(format!(
                "Simulation observations: {}",
                self.simulation.len()
            )))
            .child(
                div()
                    .pt_4()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("Choose a workspace to investigate the current model and sample."),
            );
        for workspace in [
            Workspace::Probability,
            Workspace::Distribution,
            Workspace::Analysis,
            Workspace::Simulation,
        ] {
            view = view.child(
                div()
                    .id(("overview-open", workspace as usize))
                    .px_3()
                    .py_2()
                    .w(px(260.))
                    .bg(rgb(palette.surface_secondary))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.workspace = workspace;
                        cx.notify();
                    }))
                    .child(workspace.label()),
            );
        }
        view.into_any_element()
    }

    fn probability_view(&self, palette: theme::Palette, cx: &mut Context<Self>) -> AnyElement {
        let [prior, sensitivity, false_positive] = self.bayes_inputs;
        let posterior = probability::bayes(prior, sensitivity, false_positive);
        let evidence =
            probability::total_probability(prior, sensitivity, false_positive).unwrap_or(0.0);
        let mut view = div()
            .flex_1()
            .h_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Probability"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("Bayes' theorem · adjust the event probabilities"),
            );
        for (index, label, value) in [
            (0, "Prior P(A)", prior),
            (1, "Likelihood P(B|A)", sensitivity),
            (2, "False positive P(B|¬A)", false_positive),
        ] {
            view =
                view.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(div().w(px(190.)).text_sm().child(label))
                        .child(
                            div()
                                .id(("bayes-minus", index))
                                .w(px(28.))
                                .px_2()
                                .py_1()
                                .bg(rgb(palette.surface_secondary))
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.adjust_bayes(index, -1.0, cx)
                                }))
                                .child("−"),
                        )
                        .child(div().w(px(64.)).text_center().child(format!("{value:.2}")))
                        .child(
                            div()
                                .id(("bayes-plus", index))
                                .w(px(28.))
                                .px_2()
                                .py_1()
                                .bg(rgb(palette.surface_secondary))
                                .rounded_sm()
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.adjust_bayes(index, 1.0, cx)
                                }))
                                .child("+"),
                        ),
                );
        }
        view = view
            .child(
                div()
                    .pt_4()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("P(B) = P(B|A)P(A) + P(B|¬A)(1−P(A))"),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Evidence P(B) = {evidence:.6}")),
            );
        match posterior {
            Ok(value) => {
                view = view.child(
                    div()
                        .text_lg()
                        .text_color(rgb(palette.accent))
                        .child(format!("Posterior P(A|B) = {value:.6}")),
                )
            }
            Err(error) => {
                view = view.child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.error))
                        .child(error.to_string()),
                )
            }
        }
        view.into_any_element()
    }

    fn analysis_view(&self, palette: theme::Palette, cx: &mut Context<Self>) -> AnyElement {
        let summary = summarize(&self.data).ok();
        let samples = self.histogram_plot.clone();
        let range = self.histogram_range;
        let histogram_chart = canvas(
            move |_, _, _| samples.clone(),
            move |bounds, samples, window, cx| {
                Self::draw_chart(
                    &samples,
                    bounds,
                    window,
                    cx,
                    ChartStyle {
                        range,
                        cdf: false,
                        discrete: true,
                        palette,
                    },
                );
            },
        )
        .size_full();
        div()
            .flex_1()
            .h_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Statistical Analysis"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child(format!(
                        "{} seeded observations from {} distribution",
                        self.data.len(),
                        self.kind.label()
                    )),
            )
            .child(
                div()
                    .id("analysis-resample")
                    .px_3()
                    .py_2()
                    .w(px(190.))
                    .bg(rgb(palette.surface_secondary))
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(|this, _, _, cx| this.redraw_data(cx)))
                    .child("Draw new sample"),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(180.))
                    .bg(rgb(palette.chart_background))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(histogram_chart),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("Histogram · 20 equal-width bins"),
            )
            .children(summary.map(|value| {
                div()
                    .flex()
                    .gap_4()
                    .text_sm()
                    .child(format!("Mean  {:.4}", value.mean))
                    .child(format!("Median  {:.4}", value.median))
                    .child(format!(
                        "Sample SD  {:.4}",
                        value.sample_variance.unwrap_or(0.0).sqrt()
                    ))
                    .child(format!("Range  {:.3}–{:.3}", value.minimum, value.maximum))
            }))
            .into_any_element()
    }

    fn simulation_view(&self, palette: theme::Palette, cx: &mut Context<Self>) -> AnyElement {
        let values = self.simulation.clone();
        let expected = self.spec.mean().unwrap_or(0.0);
        let last = values.last().map_or(0.0, |value| value.estimate);
        let chart = canvas(
            move |_, _, _| values.clone(),
            move |bounds, values, window, _| {
                Self::draw_running_mean(&values, expected, bounds, window, palette);
            },
        )
        .size_full();
        div()
            .flex_1()
            .h_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Simulation Lab"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child(format!(
                        "Law of Large Numbers · {} distribution",
                        self.kind.label()
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .id("simulation-minus")
                            .px_2()
                            .py_1()
                            .bg(rgb(palette.surface_secondary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.simulation_count = (this.simulation_count / 2).max(100);
                                this.refresh_simulation();
                                cx.notify();
                            }))
                            .child("−"),
                    )
                    .child(format!("{} draws", self.simulation_count))
                    .child(
                        div()
                            .id("simulation-plus")
                            .px_2()
                            .py_1()
                            .bg(rgb(palette.surface_secondary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.simulation_count = (this.simulation_count * 2).min(10000);
                                this.refresh_simulation();
                                cx.notify();
                            }))
                            .child("+"),
                    )
                    .child(
                        div()
                            .id("simulation-run")
                            .px_3()
                            .py_2()
                            .bg(rgb(palette.accent))
                            .text_color(rgb(palette.accent_text))
                            .rounded_sm()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.redraw_simulation(cx)))
                            .child("Run again"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(180.))
                    .bg(rgb(palette.chart_background))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(chart),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child("Blue: running sample mean · Orange: theoretical mean"),
            )
            .child(div().text_sm().child(format!(
                "Last estimate {last:.5}   |   Expected {expected:.5}   |   Seed {}",
                self.seed
            )))
            .into_any_element()
    }
}

impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if matches!(window.window_decorations(), Decorations::Client { .. }) {
            window.set_client_inset(px(1.));
        }
        let maximized = window.is_maximized();
        let palette = theme::palette(cx);
        let titlebar = div()
            .h(px(34.))
            .w_full()
            .flex()
            .items_center()
            .px_3()
            .gap_2()
            .bg(rgb(palette.surface_secondary))
            .border_b_1()
            .border_color(rgb(palette.border))
            .on_mouse_down(MouseButton::Left, |event, window, cx| {
                if event.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
                cx.stop_propagation();
            })
            .child(
                div()
                    .id("statera-menu-toggle")
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.65))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.menu_open = !this.menu_open;
                        cx.notify();
                    }))
                    .child(icons::ui(UiIcon::Menu, 16., palette.text_primary)),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Statera"),
            )
            .child(div().flex_1())
            .child(
                div()
                    .id("statera-minimize")
                    .w(px(28.))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.6))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, window, _| window.minimize_window())
                    .child(icons::ui(UiIcon::Minimize, 15., palette.text_primary)),
            )
            .child(
                div()
                    .id("statera-maximize")
                    .w(px(28.))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.6))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, window, _| window.zoom_window())
                    .child(icons::ui(
                        if maximized {
                            UiIcon::Restore
                        } else {
                            UiIcon::Maximize
                        },
                        14.,
                        palette.text_primary,
                    )),
            )
            .child(
                div()
                    .id("statera-close")
                    .w(px(24.))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.6))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, window, _| window.remove_window())
                    .child(icons::ui(UiIcon::Close, 16., palette.text_primary)),
            );
        let mut sidebar = div()
            .w(px(190.))
            .h_full()
            .flex()
            .flex_col()
            .p_3()
            .gap_2()
            .bg(rgb(palette.sidebar))
            .border_r_1()
            .border_color(rgb(palette.border))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child("WORKSPACES"),
            );
        for workspace in Workspace::ALL {
            let active = self.workspace == workspace;
            sidebar = sidebar.child(
                div()
                    .id(("workspace", workspace as usize))
                    .px_2()
                    .py_2()
                    .rounded_sm()
                    .cursor_pointer()
                    .bg(rgb(if active {
                        palette.surface_secondary
                    } else {
                        palette.sidebar
                    }))
                    .text_color(rgb(if active {
                        palette.accent
                    } else {
                        palette.text_secondary
                    }))
                    .hover(move |style| style.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.workspace = workspace;
                        this.menu_open = false;
                        cx.notify();
                    }))
                    .child(workspace.label()),
            );
        }
        sidebar = sidebar.child(
            div()
                .pt_4()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("Statistical Inference · planned"),
        );
        if self.workspace == Workspace::Distribution {
            sidebar = sidebar.child(
                div()
                    .pt_4()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child("DISTRIBUTIONS"),
            );
            for kind in Kind::ALL {
                let active = self.kind == kind;
                sidebar = sidebar.child(
                    div()
                        .id(("distribution-kind", kind as usize))
                        .px_2()
                        .py_2()
                        .rounded_sm()
                        .cursor_pointer()
                        .bg(rgb(if active {
                            palette.surface_secondary
                        } else {
                            palette.sidebar
                        }))
                        .text_color(rgb(if active {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        }))
                        .hover(move |s| s.bg(rgb(palette.surface_hover)))
                        .on_click(cx.listener(move |this, _, _, cx| this.select(kind, cx)))
                        .child(kind.label()),
                );
            }
        }
        let chart_samples = self.plot.clone();
        let chart_range = self.x_range;
        let discrete = self.spec.is_discrete();
        let pdf = canvas(
            move |_, _, _| chart_samples.clone(),
            move |bounds, samples, window, cx| {
                Self::draw_chart(
                    &samples,
                    bounds,
                    window,
                    cx,
                    ChartStyle {
                        range: chart_range,
                        cdf: false,
                        discrete,
                        palette,
                    },
                )
            },
        )
        .size_full();
        let cdf_samples = self.plot.clone();
        let cdf_range = self.x_range;
        let cdf = canvas(
            move |_, _, _| cdf_samples.clone(),
            move |bounds, samples, window, cx| {
                Self::draw_chart(
                    &samples,
                    bounds,
                    window,
                    cx,
                    ChartStyle {
                        range: cdf_range,
                        cdf: true,
                        discrete,
                        palette,
                    },
                )
            },
        )
        .size_full();
        let mean = self.spec.mean().unwrap_or(f64::NAN);
        let variance = self.spec.variance().unwrap_or(f64::NAN);
        let probability = self
            .spec
            .interval_probability(self.interval.0, self.interval.1)
            .unwrap_or(f64::NAN);
        let center = div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Distribution Lab"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(palette.text_secondary))
                            .child(format!("{} distribution", self.kind.label())),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child("Probability density / mass"),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(140.))
                    .rounded_sm()
                    .bg(rgb(palette.chart_background))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(pdf),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child("Cumulative distribution"),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(140.))
                    .rounded_sm()
                    .bg(rgb(palette.chart_background))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(cdf),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_secondary))
                    .child(format!(
                        "x range: {:.2} to {:.2}   •   blue: PDF/PMF   •   green: CDF",
                        self.x_range.0, self.x_range.1
                    )),
            );
        let mut properties = div()
            .w(px(264.))
            .h_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .bg(rgb(palette.sidebar))
            .border_l_1()
            .border_color(rgb(palette.border))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Parameters"),
            );
        let params: Vec<(&str, f64, Parameter)> = match self.spec {
            DistributionSpec::Normal { mean, std_dev } => vec![
                ("Mean (μ)", mean, Parameter::First),
                ("Std. deviation (σ)", std_dev, Parameter::Second),
            ],
            DistributionSpec::Uniform { lower, upper } => vec![
                ("Lower (a)", lower, Parameter::First),
                ("Upper (b)", upper, Parameter::Second),
            ],
            DistributionSpec::Binomial {
                trials,
                probability,
            } => vec![
                ("Trials (n)", trials as f64, Parameter::First),
                ("Success probability (p)", probability, Parameter::Second),
            ],
            DistributionSpec::Poisson { lambda } => vec![("Rate (λ)", lambda, Parameter::First)],
        };
        for (index, (label, value, param)) in params.into_iter().enumerate() {
            properties = properties.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.text_secondary))
                            .child(label),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id(("parameter-minus", index))
                                    .w(px(26.))
                                    .h(px(26.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .bg(rgb(palette.surface_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_parameter(param, -1.0, cx)
                                    }))
                                    .child("−"),
                            )
                            .child(div().w(px(80.)).text_center().child(format!("{value:.2}")))
                            .child(
                                div()
                                    .id(("parameter-plus", index))
                                    .w(px(26.))
                                    .h(px(26.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .bg(rgb(palette.surface_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_parameter(param, 1.0, cx)
                                    }))
                                    .child("+"),
                            ),
                    ),
            );
        }
        properties = properties
            .child(
                div()
                    .pt_2()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Properties"),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Mean                 {mean:.4}")),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Variance             {variance:.4}")),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("Std. deviation       {:.4}", variance.sqrt())),
            )
            .child(
                div()
                    .pt_2()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Interval probability"),
            );
        for (index, (label, value, lower)) in [
            ("From", self.interval.0, true),
            ("To", self.interval.1, false),
        ]
        .into_iter()
        .enumerate()
        {
            properties = properties.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(44.))
                            .text_xs()
                            .text_color(rgb(palette.text_secondary))
                            .child(label),
                    )
                    .child(
                        div()
                            .id(("interval-minus", index))
                            .w(px(22.))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_interval(lower, -1.0, cx)
                            }))
                            .child("−"),
                    )
                    .child(div().w(px(70.)).child(format!("{value:.2}")))
                    .child(
                        div()
                            .id(("interval-plus", index))
                            .w(px(22.))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_interval(lower, 1.0, cx)
                            }))
                            .child("+"),
                    ),
            );
        }
        properties = properties
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.accent))
                    .child(format!(
                        "P({:.2} ≤ X ≤ {:.2}) = {:.6}",
                        self.interval.0, self.interval.1, probability
                    )),
            )
            .child(
                div()
                    .pt_2()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Formula"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child(self.kind.formula()),
            )
            .child(
                div()
                    .pt_3()
                    .id("sample-button")
                    .px_2()
                    .py_2()
                    .rounded_sm()
                    .bg(rgb(palette.surface_secondary))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.refresh_dataset();
                        if let Ok(summary) = summarize(&this.data) {
                            this.sample_message = format!(
                                "1,000 samples · seed {} · mean {:.3}",
                                this.seed, summary.mean
                            );
                        }
                        this.seed = this.seed.wrapping_add(1);
                        cx.notify();
                    }))
                    .child("Draw 1,000 samples"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_secondary))
                    .child(self.sample_message.clone()),
            );
        let selected_theme = theme::mode(cx);
        let menu = self.menu_open.then(|| {
            div()
                .absolute()
                .top(px(34.))
                .left(px(8.))
                .w(px(235.))
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .bg(rgb(palette.surface_secondary))
                .border_1()
                .border_color(rgb(palette.border))
                .rounded_sm()
                .child(div().text_sm().child("Statera · Distribution Lab"))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_secondary))
                        .child("Probability, statistics & simulation"),
                )
                .child(
                    div()
                        .id("menu-theme")
                        .px_2()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |style| style.bg(rgb(palette.surface_hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(error) = theme::select(cx, selected_theme.opposite()) {
                                this.error = Some(format!("Could not save theme: {error}"));
                            }
                            this.menu_open = false;
                            cx.notify();
                        }))
                        .child(format!(
                            "Theme: {} · switch to {}",
                            selected_theme.label(),
                            selected_theme.opposite().label()
                        )),
                )
                .child(
                    div()
                        .id("menu-reset")
                        .px_2()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |style| style.bg(rgb(palette.surface_hover)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select(Kind::Normal, cx);
                            this.menu_open = false;
                        }))
                        .child("Reset workspace"),
                )
                .child(
                    div()
                        .id("menu-close")
                        .px_2()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |style| style.bg(rgb(palette.surface_hover)))
                        .on_click(|_, window, _| window.remove_window())
                        .child("Quit"),
                )
        });
        let content: AnyElement = match self.workspace {
            Workspace::Distribution => div()
                .flex_1()
                .flex()
                .overflow_hidden()
                .child(center)
                .child(properties)
                .into_any_element(),
            Workspace::Overview => self.overview_view(palette, cx),
            Workspace::Probability => self.probability_view(palette, cx),
            Workspace::Analysis => self.analysis_view(palette, cx),
            Workspace::Simulation => self.simulation_view(palette, cx),
        };
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(palette.background))
            .text_color(rgb(palette.text_primary))
            .child(titlebar)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    .child(sidebar)
                    .child(content),
            )
            .children(self.error.as_ref().map(|error| {
                div()
                    .px_4()
                    .py_2()
                    .bg(rgb(palette.error_surface))
                    .text_sm()
                    .child(error.clone())
            }))
            .children(menu)
    }
}

pub fn run() {
    #[cfg(target_os = "linux")]
    if !std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty()) {
        eprintln!("Statera currently requires an X11 or XWayland DISPLAY");
        std::process::exit(1);
    }
    Application::new()
        .with_assets(icons::Icons)
        .run(|cx: &mut App| {
            theme::initialize(cx);
            let bounds = Bounds::centered(None, size(px(1160.), px(760.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(820.), px(530.))),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Statera".into()),
                        appears_transparent: cfg!(any(target_os = "windows", target_os = "macos")),
                        ..Default::default()
                    }),
                    window_decorations: Some(gpui::WindowDecorations::Client),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Lab::new()),
            )
            .expect("failed to open Statera window");
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_finite_chart_data() {
        for kind in Kind::ALL {
            let spec = kind.default_spec();
            let range = Lab::range(spec);
            let samples = spec.plot_samples(range.0, range.1, 512).unwrap();
            assert!(!samples.is_empty());
            assert!(samples.iter().all(|sample| {
                sample.x.is_finite() && sample.density_or_mass.is_finite() && sample.cdf.is_finite()
            }));
        }
    }

    #[test]
    fn lab_initializes_normal_model() {
        let lab = Lab::new();
        assert_eq!(lab.kind, Kind::Normal);
        assert_eq!(lab.x_range, (-4.0, 4.0));
        assert_eq!(lab.plot.len(), 512);
    }
}
