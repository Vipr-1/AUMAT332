import type { Data, Layout } from 'plotly.js-dist-min';
import { interpY, type PhaseField, type SimTraj } from './types';

export function buildPhasePlot(field: PhaseField, twist: number): { data: Data[]; layout: Partial<Layout> } {
  // 1. Streamlines as interactive line traces
  const streamTraces: Data[] = field.streamlines.map((line, idx) => ({
    type: 'scatter',
    mode: 'lines',
    x: line.map((p) => p[0]),
    y: line.map((p) => p[1]),
    line: { color: '#3b82f6', width: 1.4 },
    showlegend: idx === 0,
    name: 'Flow Streamlines',
    hoverinfo: 'skip'
  }));

  // 2. Vector field arrows using Plotly's built-in arrow markers
  const arrowTrace: Data = {
    type: 'scatter',
    mode: 'markers',
    x: field.arrows.map((a) => a.vz),
    y: field.arrows.map((a) => a.vy),
    name: 'Acceleration Field',
    marker: {
      symbol: 'arrow',
      size: 9,
      // Plotly arrow angle: 0° = up, clockwise positive -> convert from math angle (0° = right, CCW)
      angle: field.arrows.map((a) => 90 - (Math.atan2(a.dvy, a.dvz) * 180) / Math.PI),
      color: field.arrows.map((a) => a.mag),
      colorscale: 'Viridis',
      opacity: 0.75
    },
    text: field.arrows.map((a) => `|dv/dt| = ${a.mag.toFixed(1)} m/s²`),
    hovertemplate: 'vz: %{x:.1f} m/s<br>vy: %{y:.1f} m/s<br>%{text}<extra></extra>'
  };

  // 3. Equilibrium fixed points
  const eqNoSpin: Data = {
    type: 'scatter',
    mode: 'markers',
    x: [field.eq_no_spin.vz_star],
    y: [field.eq_no_spin.vy_star],
    name: `No-spin node (${field.eq_no_spin.vz_star.toFixed(1)}, ${field.eq_no_spin.vy_star.toFixed(1)})`,
    marker: { color: '#111827', size: 10 }
  };

  const eqSpin: Data = {
    type: 'scatter',
    mode: 'markers',
    x: [field.eq_spin.vz_star],
    y: [field.eq_spin.vy_star],
    name: `Spin spiral (${field.eq_spin.vz_star.toFixed(1)}, ${field.eq_spin.vy_star.toFixed(1)})`,
    marker: { color: '#dc2626', size: 11 }
  };

  return {
    data: [arrowTrace, ...streamTraces, eqNoSpin, eqSpin],
    layout: {
      title: { text: `Transverse Velocity Flow (${twist === 0 ? 'Smoothbore' : `1:${twist}"`})`, font: { size: 14 } },
      xaxis: { title: { text: 'vz — Lateral Velocity (m/s)' }, range: [-100, 220] },
      yaxis: { title: { text: 'vy — Vertical Velocity (m/s)' }, range: [-160, 60] },
      margin: { l: 55, r: 20, t: 45, b: 45 },
      legend: { orientation: 'h', y: -0.22 }
    }
  };
}

export function buildTrajPlot(trajs: SimTraj[], windZ: number, elevDeg: number): { data: Data[]; layout: Partial<Layout> } {
  const data: Data[] = trajs.map(({ cfg, data }) => ({
    type: 'scatter',
    mode: 'lines',
    name: cfg.label,
    x: data.x,
    y: data.y,
    line: {
      color: cfg.color,
      width: cfg.width,
      dash: cfg.dash.length === 0 ? 'solid' : cfg.dash[0] > 4 ? 'dash' : 'dot'
    },
    hovertemplate: `${cfg.label}<br>x: %{x:.1f} m<br>y: %{y:.2f} m<extra></extra>`
  }));

  return {
    data,
    layout: {
      title: { text: `Bullet Trajectory (${windZ.toFixed(0)} m/s Wind, ${elevDeg.toFixed(1)}° Elev)`, font: { size: 14 } },
      xaxis: { title: { text: 'Downrange Distance x (m)' }, range: [0, 1000] },
      yaxis: { title: { text: 'Altitude y (m)' } },
      shapes: [{ type: 'line', x0: 0, x1: 1000, y0: 0, y1: 0, line: { color: '#9ca3af', dash: 'dashdot', width: 1 } }],
      margin: { l: 55, r: 20, t: 45, b: 45 },
      legend: { orientation: 'h', y: -0.22 }
    }
  };
}

export function buildShiftPlot(trajs: SimTraj[]): { data: Data[]; layout: Partial<Layout> } {
  const ref = trajs[0].data;
  const xs = Array.from({ length: 250 }, (_, i) => (i / 249) * 1000);

  const data: Data[] = trajs.slice(1).map(({ cfg, data }) => ({
    type: 'scatter',
    mode: 'lines',
    name: cfg.label,
    x: xs,
    y: xs.map((x) => interpY(data, x) - interpY(ref, x)),
    line: {
      color: cfg.color,
      width: cfg.width,
      dash: cfg.dash.length === 0 ? 'solid' : cfg.dash[0] > 4 ? 'dash' : 'dot'
    },
    hovertemplate: `${cfg.label}<br>x: %{x:.1f} m<br>Δy: %{y:.3f} m<extra></extra>`
  }));

  return {
    data,
    layout: {
      title: { text: 'Vertical Magnus Shift Δy = y_spin − y_no-spin', font: { size: 14 } },
      xaxis: { title: { text: 'Downrange Distance x (m)' }, range: [0, 1000] },
      yaxis: { title: { text: 'Vertical Deflection Δy (m)' } },
      shapes: [{ type: 'line', x0: 0, x1: 1000, y0: 0, y1: 0, line: { color: '#111827', dash: 'dash', width: 1 } }],
      margin: { l: 55, r: 20, t: 45, b: 45 },
      legend: { orientation: 'h', y: -0.22 }
    }
  };
}
