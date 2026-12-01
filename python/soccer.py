#!/usr/bin/env python3
"""Reproduce the figures and table in latex/paper.tex (soccer-ball Magnus model).

Model (paper eq. magnus_ode):
    vx' = -c v vx - beta vy
    vy' = -g - c v vy + beta vx,        v = sqrt(vx^2 + vy^2)

Usage:
    python3 soccer.py              # writes figures to python/figs/ and prints the table
    python3 soccer.py --out ../latex   # write straight into the paper folder
"""
import argparse
import os

import matplotlib.pyplot as plt
import numpy as np

# ----------------------------------------------------------------------------
# Parameters (paper, Section 3)
# ----------------------------------------------------------------------------
g = 9.81                      # m/s^2
rho = 1.225                   # kg/m^3
CD = 0.25
M = 0.43                      # kg
R = 0.11                      # m
A = np.pi * R**2
c = rho * CD * A / (2 * M)    # 0.01354 1/m
vT = np.sqrt(g / c)           # 26.9 m/s
s = 0.00596                   # beta = 2*pi*s*n  (n in rev/s)
beta_c = np.sqrt(c * g / (2 * np.sqrt(5)))   # 0.172 1/s

V0, THETA0 = 26.0, 25.0       # kick used in Figs. 2 and 3
BETA_FIG2 = 0.65

NAVY, MUTED = "#0f172a", "#475569"
BLUE, PURPLE, TEAL, RED, ORANGE = "#1d4ed8", "#7c3aed", "#0d9488", "#dc2626", "#d97706"
BG = "#f8fafc"


# ----------------------------------------------------------------------------
# Model
# ----------------------------------------------------------------------------
def rhs(state, beta):
    x, y, vx, vy = state
    v = np.hypot(vx, vy)
    return np.array([vx, vy, -c * v * vx - beta * vy, -g - c * v * vy + beta * vx])


def rk4_step(state, beta, h):
    k1 = rhs(state, beta)
    k2 = rhs(state + 0.5 * h * k1, beta)
    k3 = rhs(state + 0.5 * h * k2, beta)
    k4 = rhs(state + h * k3, beta)
    return state + (h / 6) * (k1 + 2 * k2 + 2 * k3 + k4)


def equilibrium(beta):
    """Exact fixed point (vx*, vy*): z = V^2 solves c^2 z^2 + beta^2 z - g^2 = 0."""
    z = (-beta**2 + np.sqrt(beta**4 + 4 * c**2 * g**2)) / (2 * c**2)
    a = c * np.sqrt(z)
    return beta * g / (a**2 + beta**2), -a * g / (a**2 + beta**2)


def kick(beta, v0=V0, theta=THETA0, h=1e-3):
    """RK4 trajectory from launch until the ball returns to y = 0 (linear interp at landing)."""
    th = np.radians(theta)
    state = np.array([0.0, 0.0, v0 * np.cos(th), v0 * np.sin(th)])
    path, t = [np.concatenate([[0.0], state])], 0.0
    while True:
        new = rk4_step(state, beta, h)
        if new[1] < 0:
            f = state[1] / (state[1] - new[1])
            end = state + f * (new - state)
            path.append(np.concatenate([[t + f * h], end]))
            return np.array(path)           # columns: t, x, y, vx, vy
        state, t = new, t + h
        path.append(np.concatenate([[t], state]))


def velocity_path(beta, v0, t_end=12.0, h=0.01):
    """Trajectory in the (vx, vy) plane from the velocity v0 = (vx, vy)."""
    state = np.array([0.0, 0.0, *v0])
    pts = [state[2:].copy()]
    for _ in range(int(t_end / h)):
        state = rk4_step(state, beta, h)
        pts.append(state[2:].copy())
    return np.array(pts)


# ----------------------------------------------------------------------------
# Plot helpers
# ----------------------------------------------------------------------------
def style(ax):
    ax.set_facecolor(BG)
    ax.grid(True, ls=":", alpha=0.4)
    for sp in ax.spines.values():
        sp.set_color(MUTED)


def field(ax, beta, xlim, ylim, n=22):
    X, Y = np.meshgrid(np.linspace(*xlim, n), np.linspace(*ylim, n))
    V = np.hypot(X, Y)
    U = -c * V * X - beta * Y
    W = -g - c * V * Y + beta * X
    mag = np.hypot(U, W)
    ax.quiver(X, Y, U / mag, W / mag, color="#94a3b8", alpha=0.7, width=0.003,
              pivot="mid", scale=40)


def arrow_on(ax, pts, color, lw, k=None):
    ax.plot(pts[:, 0], pts[:, 1], color=color, lw=lw)
    k = len(pts) // 4 if k is None else k
    ax.annotate("", xy=pts[k + 1], xytext=pts[k],
                arrowprops=dict(arrowstyle="->", color=color, lw=lw))


# ----------------------------------------------------------------------------
# Figures
# ----------------------------------------------------------------------------
def fig1_drag_phase(out):
    fig, ax = plt.subplots(figsize=(6.4, 5.0))
    style(ax)
    xlim, ylim = (-35, 35), (-42, 24)
    field(ax, 0.0, xlim, ylim, n=26)
    for v0 in [(-30, 20), (-28, 4), (-25, -38), (30, 20), (28, 4), (25, -38), (0, 20), (0, -40)]:
        pts = velocity_path(0.0, v0, t_end=20, h=0.01)
        arrow_on(ax, pts, NAVY, 1.4, k=len(pts) // 20)
    ax.scatter([0], [-vT], s=70, color=RED, edgecolor="white", zorder=5,
               label=rf"Terminal Equilibrium $\mathbf{{v}}^*=(0,\ -{vT:.1f}$ m/s$)$")
    ax.set(xlim=xlim, ylim=ylim, xlabel=r"Horizontal Velocity $v_x$ (m/s)",
           ylabel=r"Vertical Velocity $v_y$ (m/s)")
    ax.set_title(r"Velocity Phase Portrait: Quadratic Drag Only ($\beta=0$)", fontweight="bold")
    ax.legend(loc="upper right", fontsize=8)
    fig.tight_layout()
    fig.savefig(os.path.join(out, "paper_fig1_drag_phase.png"), dpi=300)
    plt.close(fig)


def fig2_comparison(out):
    th = np.radians(THETA0)
    v_init = (V0 * np.cos(th), V0 * np.sin(th))
    fig, axes = plt.subplots(1, 2, figsize=(11, 4.4), sharey=True)
    xlim, ylim = (-10, 32), (-36, 20)
    panels = [(0.0, BLUE, r"No Spin ($\beta=0$): Direct Approach"),
              (BETA_FIG2, PURPLE, rf"Backspin ($\beta={BETA_FIG2}$ s$^{{-1}}$): Spiraling Approach")]
    for ax, (beta, col, title) in zip(axes, panels):
        style(ax)
        field(ax, beta, xlim, ylim, n=20)
        for v0 in [(20, -30), (30, 15), (-8, 10)]:
            p = velocity_path(beta, v0, t_end=25)
            ax.plot(p[:, 0], p[:, 1], color="#94a3b8", lw=1)
        p = velocity_path(beta, v_init, t_end=25)
        ax.plot(p[:, 0], p[:, 1], color=col, lw=3,
                label=rf"Kick path ($v_0={V0:.0f}$ m/s, ${THETA0:.0f}^\circ$)")
        ax.scatter(*v_init, s=60, color=ORANGE, zorder=5, label=r"Initial velocity $\mathbf{v}(0)$")
        ex, ey = equilibrium(beta)
        ax.scatter([ex], [ey], s=70, color=RED, zorder=6,
                   label=rf"Equilibrium $\mathbf{{v}}^*=({ex:.1f},\ {ey:.1f})$")
        ax.set(xlim=xlim, ylim=ylim, xlabel=r"Horizontal Velocity $v_x$ (m/s)")
        ax.set_title(title, fontweight="bold", fontsize=11)
        ax.legend(loc="upper left", fontsize=7.5)
    axes[0].set_ylabel(r"Vertical Velocity $v_y$ (m/s)")
    fig.tight_layout()
    fig.savefig(os.path.join(out, "paper_fig2_comparison_phase.png"), dpi=300)
    plt.close(fig)


CASES = [("No Spin", 0.0, NAVY, "-"),
         ("Moderate Backspin", 0.25, TEAL, "-"),
         ("Strong Backspin", 0.45, PURPLE, "-"),
         ("Moderate Topspin", -0.25, RED, "--")]


def fig3_trajectories(out):
    fig, ax = plt.subplots(figsize=(8, 4.8))
    style(ax)
    th = np.radians(THETA0)
    xs = np.linspace(0, V0**2 * np.sin(2 * th) / g, 200)
    ax.plot(xs, xs * np.tan(th) - g * xs**2 / (2 * (V0 * np.cos(th))**2),
            ls=":", color="#94a3b8", lw=2.5, label=r"Vacuum parabola ($c=0,\ \beta=0$)")
    for name, beta, col, ls in CASES:
        p = kick(beta)
        rev = abs(beta) / (2 * np.pi * s)
        spin = rf"$\beta={beta:+.2f}$ s$^{{-1}}$, {rev:.1f} rev/s" if beta else r"$\beta=0$"
        ax.plot(p[:, 1], p[:, 2], color=col, ls=ls, lw=3,
                label=rf"{name} ({spin}): $R={p[-1, 1]:.1f}$ m, $H={p[:, 2].max():.1f}$ m")
    ax.set(xlim=(0, 62), ylim=(0, 18.5), xlabel=r"Horizontal Distance $x$ (m)",
           ylabel=r"Height $y$ (m)")
    ax.set_title(rf"Physical Trajectories Under Identical Launch ($v_0={V0:.0f}$ m/s, "
                 rf"$\theta_0={THETA0:.0f}^\circ$)", fontweight="bold")
    ax.legend(loc="upper right", fontsize=7.5)
    fig.tight_layout()
    fig.savefig(os.path.join(out, "paper_fig3_trajectories.png"), dpi=300)
    plt.close(fig)


def fig_beta_branch(out):
    plt.rcParams["mathtext.fontset"] = "stix"
    plt.rcParams["font.family"] = "STIXGeneral"
    betas = np.linspace(-0.65, 0.65, 801)
    vy = np.array([equilibrium(b)[1] for b in betas])
    fig, ax = plt.subplots(figsize=(8, 3.3))
    ax.plot(betas, vy, color="#1d4ed8", lw=2.5)
    for b in (-beta_c, beta_c):
        ax.axvline(b, ymin=0.0, ymax=0.9, color="gray", ls=":", lw=2)
    ax.text(-0.42, -1.5, "Spiral", ha="center", fontsize=14)
    ax.text(0.0, -1.5, "Node", ha="center", fontsize=14)
    ax.text(0.42, -1.5, "Spiral", ha="center", fontsize=14)
    ax.set(xlim=(-0.65, 0.65), ylim=(-30, 0))
    ax.set_xticks([-0.65, -beta_c, 0, beta_c, 0.65])
    ax.set_xticklabels(["−0.65", r"$-\beta_c$", "0", r"$\beta_c$", "0.65"])
    ax.set_xlabel(r"Signed spin parameter $\beta$ (s$^{-1}$)")
    ax.set_ylabel(r"$v_y^*$ (m/s)")
    ax.spines[["top", "right"]].set_visible(False)
    fig.tight_layout()
    fig.savefig(os.path.join(out, "paper_fig_beta_branch.pdf"))
    plt.close(fig)


def print_table():
    print(f"c = {c:.5f} 1/m   v_T = {vT:.2f} m/s   beta_c = {beta_c:.4f} 1/s "
          f"({beta_c / (2 * np.pi * s):.1f} rev/s)")
    print(f"equilibrium at beta={BETA_FIG2}: ({equilibrium(BETA_FIG2)[0]:.1f}, "
          f"{equilibrium(BETA_FIG2)[1]:.1f}) m/s\n")
    print(f"{'Spin':<20}{'beta':>7}{'Range (m)':>11}{'Peak (m)':>10}{'Time (s)':>10}")
    for name, beta, *_ in CASES:
        p = kick(beta)
        print(f"{name:<20}{beta:>+7.2f}{p[-1, 1]:>11.2f}{p[:, 2].max():>10.2f}{p[-1, 0]:>10.2f}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--out", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "figs"),
                    help="output directory (default: python/figs)")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    print_table()
    fig1_drag_phase(args.out)
    fig2_comparison(args.out)
    fig3_trajectories(args.out)
    fig_beta_branch(args.out)
    print(f"\nFigures written to {os.path.abspath(args.out)}")
