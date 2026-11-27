#!/usr/bin/env python3
import numpy as np
import scipy as sci
import matplotlib.pyplot as plt

#created with help from gemini 4 neon (high thinking)

#######Parameters#######

#Physical constants
gravity = 9.81 #m/s^2
rho = 1.225 #kg/m^3 (air density at sea level)

#Bullet characteristics for .303 Birtish Ball
mass = 0.01128 #kg
diameter = 0.007925 #m
radius = diameter/2
area = np.pi * radius**2 #m^2 (cross sectional area)
muzzleVelocity = 743.7 #m/s (based on SMLE Mk III)
dragCoefficent = 0.30
magnusCoefficent = 0.50 #tunable parameter

#dynamical systems constants
drag = rho * dragCoefficent * area / (2.0*mass)
kMagnus = rho * area * radius



#find how fast the bullet is spinning from muzzle velocity and twist rate of the rifling
def spin_rate(v0, twist_in):
    """Angular spin rate omega (rad/s) from muzzle velocity and twist (in/turn)."""
    if twist_in is None or np.isinf(twist_in):
        return 0.0
    twist_m = twist_in * 0.0254
    return 2.0 * np.pi * v0 / twist_m



def derivatives(state, omega_vec, wind):
    """3D autonomous ODE system: state = [x, y, z, vx, vy, vz]."""
    vx, vy, vz = state[3], state[4], state[5]
    v = np.array([vx, vy, vz])
    v_rel = v - wind
    speed = np.linalg.norm(v_rel)

    a_grav = np.array([0.0, -gravity, 0.0])
    a_drag = -drag * speed * v_rel
    a_magnus = kMagnus * np.cross(omega_vec, v_rel)

    a = a_grav + a_drag + a_magnus
    return np.array([vx, vy, vz, a[0], a[1], a[2]])

def simulate_rk4(twist_in, hand=-1, elev_deg=1.0, wind_z=10.0, dt=0.002, x_max=1000.0):
    """Integrate bullet trajectory with RK4. hand=-1 is left-hand (SMLE Mk III)."""
    elev = np.radians(elev_deg)
    u_hat = np.array([np.cos(elev), np.sin(elev), 0.0])  # Fixed barrel spin axis
    omega_vec = hand * spin_rate(muzzleVelocity, twist_in) * u_hat
    wind = np.array([0.0, 0.0, wind_z])

    state = np.array([0.0, 0.0, 0.0, muzzleVelocity * np.cos(elev), muzzleVelocity * np.sin(elev), 0.0])
    history = [state.copy()]

    t = 0.0
    while state[0] < x_max and t < 5.0:
        k1 = derivatives(state, omega_vec, wind)
        k2 = derivatives(state + 0.5 * dt * k1, omega_vec, wind)
        k3 = derivatives(state + 0.5 * dt * k2, omega_vec, wind)
        k4 = derivatives(state + dt * k3, omega_vec, wind)
        state = state + (dt / 6.0) * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
        t += dt
        history.append(state.copy())

    return np.array(history)






def transverse_equilibrium(beta, wind_z):
    """Exact fixed point (vz*, vy*) from Section 4's quadratic c^2 z^2 + b^2 z - g^2 = 0."""
    z = (-beta**2 + np.sqrt(beta**4 + 4.0 * drag**2 * gravity**2)) / (2.0 * drag**2)
    V = np.sqrt(z)
    a = drag * V
    vz_star = wind_z - (beta * gravity) / (a**2 + beta**2)
    vy_star = -(a * gravity) / (a**2 + beta**2)
    return vz_star, vy_star


# -----------------------------------------------------------------------------
# 2. Run Simulations & Build Plots
# -----------------------------------------------------------------------------
WIND_Z = 10.0   # 10 m/s (~22 mph) left-to-right crosswind to expose Magnus lift/drop
ELEV_DEG = 1.0  # Sight elevation angle for ~1000 m arc

configs = [
    ("No Spin (Smoothbore)",      None,  0, "--", "black",     1.8),
    ("1:14\" LH (Slow Twist)",    14.0, -1, "-",  "#6baed6",   1.8),
    ("1:10\" LH (SMLE Mk III)",   10.0, -1, "-",  "#d62728",   2.6),
    ("1:7\" LH (Fast Twist)",      7.0, -1, "-",  "#8c2d04",   1.8),
    ("1:10\" RH (Right-Hand)",    10.0, +1, ":",  "#2ca02c",   2.2),
]

trajs = {}
for label, twist, hand, *_ in configs:
    trajs[label] = simulate_rk4(twist, hand=hand, elev_deg=ELEV_DEG, wind_z=WIND_Z)

fig, axes = plt.subplots(1, 3, figsize=(16.5, 5.2), constrained_layout=True)

# --- Panel 1: Transverse Velocity Phase Portrait (Flows) for SMLE Mk III ---
ax0 = axes[0]
beta_smle = -1 * kMagnus * spin_rate(muzzleVelocity, 10.0)  # Left-hand 1:10"
vz_grid = np.linspace(-100, 220, 40)
vy_grid = np.linspace(-160, 60, 40)
VZ, VY = np.meshgrid(vz_grid, vy_grid)

V_rel = np.hypot(VZ - WIND_Z, VY)
DVZ = -drag * V_rel * (VZ - WIND_Z) + beta_smle * VY
DVY = -gravity - drag * V_rel * VY - beta_smle * (VZ - WIND_Z)
mag = np.hypot(DVZ, DVY)

strm = ax0.streamplot(
    VZ, VY, DVZ, DVY, color=mag, cmap="viridis", density=1.35, linewidth=1.1, arrowsize=1.0
)

# Mark no-spin node vs. spinning spiral equilibrium
vz_eq0, vy_eq0 = transverse_equilibrium(0.0, WIND_Z)
vz_eq1, vy_eq1 = transverse_equilibrium(beta_smle, WIND_Z)
ax0.scatter([vz_eq0], [vy_eq0], color="black", s=65, zorder=5, label=f"No-spin node ({vz_eq0:.1f}, {vy_eq0:.1f})")
ax0.scatter([vz_eq1], [vy_eq1], color="red", s=75, zorder=6, label=f"SMLE spiral ({vz_eq1:.1f}, {vy_eq1:.1f})")

ax0.set_title("Transverse Velocity Flow (SMLE 1:10\" LH)\nAt $v_x=0$ Asymptotic Plane", fontsize=11)
ax0.set_xlabel(r"$v_z$ — Lateral Velocity (m/s, +Right)")
ax0.set_ylabel(r"$v_y$ — Vertical Velocity (m/s, +Up)")
ax0.grid(True, alpha=0.3)
ax0.legend(loc="upper right", fontsize=8.5)

# --- Panel 2: Side-View Trajectory y(x) ---
ax1 = axes[1]
for label, _, _, ls, col, lw in configs:
    tr = trajs[label]
    ax1.plot(tr[:, 0], tr[:, 1], linestyle=ls, color=col, linewidth=lw, label=label)

ax1.axhline(0.0, color="gray", linestyle="-.", linewidth=0.9, alpha=0.7)
ax1.set_title(f"Bullet Trajectory in {WIND_Z:.0f} m/s Crosswind\n(SMLE .303 Mk VII, {ELEV_DEG}° Elevation)", fontsize=11)
ax1.set_xlabel("Downrange Distance $x$ (m)")
ax1.set_ylabel("Altitude $y$ (m)")
ax1.grid(True, alpha=0.3)
ax1.legend(loc="lower left", fontsize=8.5)

# --- Panel 3: Isolated Vertical Magnus Deflection vs. Range ---
ax2 = axes[2]
x_common = np.linspace(0, 1000, 500)
y_ref = np.interp(x_common, trajs["No Spin (Smoothbore)"][:, 0], trajs["No Spin (Smoothbore)"][:, 1])

for label, _, _, ls, col, lw in configs[1:]:
    tr = trajs[label]
    y_interp = np.interp(x_common, tr[:, 0], tr[:, 1])
    delta_y = y_interp - y_ref
    ax2.plot(x_common, delta_y, linestyle=ls, color=col, linewidth=lw, label=label)

ax2.axhline(0.0, color="black", linestyle="--", linewidth=1.0, alpha=0.7)
ax2.set_title("Vertical Magnus Shift $\\Delta y = y_{\\mathrm{spin}} - y_{\\mathrm{no\\text{-}spin}}$\n(Left-to-Right Crosswind)", fontsize=11)
ax2.set_xlabel("Downrange Distance $x$ (m)")
ax2.set_ylabel("Vertical Deflection $\\Delta y$ (m)")
ax2.grid(True, alpha=0.3)
ax2.legend(loc="lower left", fontsize=8.5)



plt.show()




