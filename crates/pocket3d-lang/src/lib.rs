//! Pipe-style declarative 3D DSL (`box(1,1,1) | move(0,0,0.5) | mat("brass")`).

use std::collections::HashMap;
use std::f64::consts::PI;

use pocket3d_core::{
    csg_intersect, csg_subtract, csg_union, Material, Mesh, Part, SceneCamera, SceneLight, Shader,
    Vec3,
};

pub const SPEC_TEXT: &str = "\
pocket3d-rs Pipe DSL (v0.3.0, Z-up, right-handed)
--------------------------------------------------
Primitives:
  box(w, d, h, at=(x,y,z))
  bevel_box(w, d, h, r=0.08, at=(x,y,z))   # chamfered watertight solid
  plane(size, at=(x,y,z))
  sphere(r, segs=24, at=(x,y,z))
  cyl(r, h, segs=24, at=(x,y,z))          # or cyl(r_bot, r_top, h, segs=24)
  cone(r, h, segs=24, at=(x,y,z))
  hollow_cyl(r_outer, wall, h, segs=32)    # watertight cup/mug body
  torus(major, minor, segs=28, minor_segs=14)
  vase(r_base, r_mid, r_top, h, segs=32)   # smooth lathe profile solid

Pipe ops (chain with `|`):
  | move(x, y, z)
  | rot(rx_deg, ry_deg, rz_deg, origin=(0,0,0))
  | scale(s) or scale(sx, sy, sz)
  | mirror(\"x\"|\"y\"|\"z\")
  | array(count, dx, dy, dz)
  | radial(count, radius)
  | on(other_part_or_z)                    # sit bottom Z cleanly on target
  | join(other_part)                       # merge meshes (fast non-boolean)
  | add(other_part)                        # exact BSP CSG union (A ∪ B)
  | cut(other_part)                        # exact BSP CSG subtract (A \\ B)
  | intersect(other_part)                  # exact BSP CSG intersect (A ∩ B)
  | shell(thickness)                       # hollow inward shell copy
  | smooth()                               # enable smooth vertex normals
  | mat(\"preset\", color=(r,g,b), metallic=0, roughness=0.4, emission=(r,g,b), transmission=0, shader=\"wood\")
    presets: brass, gold, steel, brushed_steel, chrome, copper, ceramic, wood, walnut, marble, checker, glass, matte, clay, light
    shaders: solid, wood, marble, checker, brushed

Scene directives:
  camera((px,py,pz), (tx,ty,tz), fov=42)
  light((px,py,pz), color=(1,1,1), intensity=18, radius=0.4)
  sky(zenith=(0.14,0.28,0.62), horizon=(0.78,0.84,0.92), ground=(0.22,0.20,0.18))
  render(width=640, height=360, samples=16, frames=1, fps=24, denoise=1)

Math & animation clock (injected every frame):
  t (sec), frame, frames, fps, pi
  sin, cos, tan, sqrt, abs, radians, degrees, min, max, clamp(x,lo,hi), lerp(a,b,x), ease(x)
";

#[derive(Debug, Clone)]
pub struct SkyConfig {
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub ground: Vec3,
}

impl Default for SkyConfig {
    fn default() -> Self {
        Self {
            zenith: Vec3::new(0.14, 0.28, 0.62),
            horizon: Vec3::new(0.80, 0.85, 0.92),
            ground: Vec3::new(0.16, 0.15, 0.14),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub width: u32,
    pub height: u32,
    pub samples: u32,
    pub frames: u32,
    pub fps: u32,
    pub denoise: bool,
    pub bloom: f32,
    pub motion_blur: u32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            width: 640,
            height: 360,
            samples: 12,
            frames: 1,
            fps: 24,
            denoise: true,
            bloom: 0.0,
            motion_blur: 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EvalContext {
    pub frame: u32,
    pub frames: u32,
    pub fps: u32,
}

impl Default for EvalContext {
    fn default() -> Self {
        Self {
            frame: 0,
            frames: 1,
            fps: 24,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub parts: Vec<Part>,
    pub camera: SceneCamera,
    pub lights: Vec<SceneLight>,
    pub sky: SkyConfig,
    pub render: RenderConfig,
}

#[derive(Debug, Clone)]
enum Value {
    Num(f64),
    Str(String),
    Vec3(Vec3),
    Part(Part),
}

impl Value {
    fn as_num(&self, line: usize, ctx: &str) -> Result<f64, String> {
        match self {
            Value::Num(n) => Ok(*n),
            _ => Err(format!("line {}: expected number for {}", line, ctx)),
        }
    }
    fn as_str(&self, line: usize, ctx: &str) -> Result<String, String> {
        match self {
            Value::Str(s) => Ok(s.clone()),
            _ => Err(format!("line {}: expected string for {}", line, ctx)),
        }
    }
    fn as_vec3(&self, line: usize, ctx: &str) -> Result<Vec3, String> {
        match self {
            Value::Vec3(v) => Ok(*v),
            Value::Num(n) => Ok(Vec3::new(*n, *n, *n)),
            _ => Err(format!("line {}: expected vec3 (x,y,z) for {}", line, ctx)),
        }
    }
    fn as_part(&self, line: usize, ctx: &str) -> Result<Part, String> {
        match self {
            Value::Part(p) => Ok(p.clone()),
            _ => Err(format!("line {}: expected 3D part for {}", line, ctx)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    LParen,
    RParen,
    Comma,
    Eq,
    Pipe,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Eof,
}

fn tokenize(line: &str, line_no: usize) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '#' {
            break;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            break;
        }
        match c {
            '(' => { out.push(Tok::LParen); i += 1; }
            ')' => { out.push(Tok::RParen); i += 1; }
            ',' => { out.push(Tok::Comma); i += 1; }
            '=' => { out.push(Tok::Eq); i += 1; }
            '|' => { out.push(Tok::Pipe); i += 1; }
            '+' => { out.push(Tok::Plus); i += 1; }
            '-' => { out.push(Tok::Minus); i += 1; }
            '*' => { out.push(Tok::Star); i += 1; }
            '/' => { out.push(Tok::Slash); i += 1; }
            '^' => { out.push(Tok::Caret); i += 1; }
            '"' | '\'' => {
                let quote = c;
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != quote {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                    }
                    s.push(chars[i]);
                    i += 1;
                }
                if i >= chars.len() {
                    return Err(format!("line {}: unterminated string", line_no));
                }
                i += 1;
                out.push(Tok::Str(s));
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let raw: String = chars[start..i].iter().collect();
                let n = raw.parse::<f64>().map_err(|_| format!("line {}: invalid number '{}'", line_no, raw))?;
                out.push(Tok::Num(n));
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let id: String = chars[start..i].iter().collect();
                out.push(Tok::Ident(id));
            }
            _ => return Err(format!("line {}: unexpected character '{}'", line_no, c)),
        }
    }
    out.push(Tok::Eof);
    Ok(out)
}

struct Parser<'a> {
    toks: Vec<Tok>,
    pos: usize,
    line: usize,
    vars: &'a mut HashMap<String, Value>,
    scene: &'a mut Scene,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).unwrap_or(&Tok::Eof)
    }
    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }
    fn expect(&mut self, expected: &Tok) -> Result<(), String> {
        let got = self.next();
        if &got == expected {
            Ok(())
        } else {
            Err(format!("line {}: expected {:?}, got {:?}", self.line, expected, got))
        }
    }

    fn parse_call_args(&mut self) -> Result<(Vec<Value>, HashMap<String, Value>), String> {
        self.expect(&Tok::LParen)?;
        let mut pos_args = Vec::new();
        let mut kw_args = HashMap::new();
        if self.peek() == &Tok::RParen {
            self.next();
            return Ok((pos_args, kw_args));
        }
        loop {
            if let Tok::Ident(name) = self.peek().clone() {
                if self.toks.get(self.pos + 1) == Some(&Tok::Eq) {
                    self.next(); // name
                    self.next(); // =
                    let val = self.parse_expr()?;
                    kw_args.insert(name, val);
                } else {
                    pos_args.push(self.parse_expr()?);
                }
            } else {
                pos_args.push(self.parse_expr()?);
            }
            if self.peek() == &Tok::Comma {
                self.next();
                if self.peek() == &Tok::RParen {
                    self.next();
                    break;
                }
            } else {
                self.expect(&Tok::RParen)?;
                break;
            }
        }
        Ok((pos_args, kw_args))
    }

    fn parse_statement(&mut self) -> Result<(), String> {
        if self.peek() == &Tok::Eof {
            return Ok(());
        }
        // Check assignment: ident = expr
        if let Tok::Ident(name) = self.peek().clone() {
            if self.toks.get(self.pos + 1) == Some(&Tok::Eq) {
                self.next();
                self.next();
                let mut val = self.parse_expr()?;
                if let Value::Part(ref mut p) = val {
                    p.name = name.clone();
                }
                self.vars.insert(name, val);
                return Ok(());
            }
        }
        // Expression statement (directives return Num(0), bare part ignored)
        let _ = self.parse_expr()?;
        Ok(())
    }

    fn parse_expr(&mut self) -> Result<Value, String> {
        let mut lhs = self.parse_add()?;
        while self.peek() == &Tok::Pipe {
            self.next();
            let op_name = match self.next() {
                Tok::Ident(s) => s,
                other => return Err(format!("line {}: expected op name after '|', got {:?}", self.line, other)),
            };
            let (args, kw) = self.parse_call_args()?;
            lhs = self.apply_pipe(lhs, &op_name, args, kw)?;
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Value, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            match self.peek() {
                Tok::Plus => {
                    self.next();
                    let rhs = self.parse_mul()?;
                    lhs = Value::Num(lhs.as_num(self.line, "+")? + rhs.as_num(self.line, "+")?);
                }
                Tok::Minus => {
                    self.next();
                    let rhs = self.parse_mul()?;
                    lhs = Value::Num(lhs.as_num(self.line, "-")? - rhs.as_num(self.line, "-")?);
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Value, String> {
        let mut lhs = self.parse_pow()?;
        loop {
            match self.peek() {
                Tok::Star => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    lhs = Value::Num(lhs.as_num(self.line, "*")? * rhs.as_num(self.line, "*")?);
                }
                Tok::Slash => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    let d = rhs.as_num(self.line, "/")?;
                    if d.abs() < 1e-12 {
                        return Err(format!("line {}: division by zero", self.line));
                    }
                    lhs = Value::Num(lhs.as_num(self.line, "/")? / d);
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_pow(&mut self) -> Result<Value, String> {
        let base = self.parse_unary()?;
        if self.peek() == &Tok::Caret {
            self.next();
            let exp = self.parse_pow()?;
            return Ok(Value::Num(base.as_num(self.line, "^")?.powf(exp.as_num(self.line, "^")?)));
        }
        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<Value, String> {
        if self.peek() == &Tok::Minus {
            self.next();
            let v = self.parse_unary()?;
            return Ok(Value::Num(-v.as_num(self.line, "unary -")?));
        }
        if self.peek() == &Tok::Plus {
            self.next();
            return self.parse_unary();
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Value, String> {
        match self.next() {
            Tok::Num(n) => Ok(Value::Num(n)),
            Tok::Str(s) => Ok(Value::Str(s)),
            Tok::LParen => {
                let first = self.parse_expr()?;
                if self.peek() == &Tok::Comma {
                    self.next();
                    let second = self.parse_expr()?;
                    self.expect(&Tok::Comma)?;
                    let third = self.parse_expr()?;
                    self.expect(&Tok::RParen)?;
                    Ok(Value::Vec3(Vec3::new(
                        first.as_num(self.line, "vec3.x")?,
                        second.as_num(self.line, "vec3.y")?,
                        third.as_num(self.line, "vec3.z")?,
                    )))
                } else {
                    self.expect(&Tok::RParen)?;
                    Ok(first)
                }
            }
            Tok::Ident(name) => {
                if self.peek() == &Tok::LParen {
                    let (args, kw) = self.parse_call_args()?;
                    self.eval_func(&name, args, kw)
                } else if let Some(v) = self.vars.get(&name) {
                    Ok(v.clone())
                } else {
                    Err(format!("line {}: unknown identifier '{}'", self.line, name))
                }
            }
            other => Err(format!("line {}: unexpected token {:?}", self.line, other)),
        }
    }

    fn eval_func(
        &mut self,
        name: &str,
        args: Vec<Value>,
        kw: HashMap<String, Value>,
    ) -> Result<Value, String> {
        let l = self.line;
        let maybe_at = |m: &mut Mesh| -> Result<(), String> {
            if let Some(at) = kw.get("at") {
                m.translate(at.as_vec3(l, "at")?);
            }
            Ok(())
        };
        let segs_opt = |default: usize| -> Result<usize, String> {
            match kw.get("segs") {
                Some(v) => Ok(v.as_num(l, "segs")?.max(6.0) as usize),
                None => Ok(default),
            }
        };

        match name {
            // Math helpers
            "sin" => Ok(Value::Num(args[0].as_num(l, "sin")?.sin())),
            "cos" => Ok(Value::Num(args[0].as_num(l, "cos")?.cos())),
            "tan" => Ok(Value::Num(args[0].as_num(l, "tan")?.tan())),
            "sqrt" => Ok(Value::Num(args[0].as_num(l, "sqrt")?.sqrt())),
            "abs" => Ok(Value::Num(args[0].as_num(l, "abs")?.abs())),
            "radians" => Ok(Value::Num(args[0].as_num(l, "radians")?.to_radians())),
            "degrees" => Ok(Value::Num(args[0].as_num(l, "degrees")?.to_degrees())),
            "min" => Ok(Value::Num(args[0].as_num(l, "min")?.min(args[1].as_num(l, "min")?))),
            "max" => Ok(Value::Num(args[0].as_num(l, "max")?.max(args[1].as_num(l, "max")?))),
            "clamp" => Ok(Value::Num(args[0].as_num(l, "clamp")?.clamp(args[1].as_num(l, "clamp.lo")?, args[2].as_num(l, "clamp.hi")?))),
            "lerp" => {
                let a = args[0].as_num(l, "lerp.a")?;
                let b = args[1].as_num(l, "lerp.b")?;
                let x = args[2].as_num(l, "lerp.x")?;
                Ok(Value::Num(a + (b - a) * x))
            }
            "ease" | "ease_in_out" => {
                let x = args[0].as_num(l, "ease")?.clamp(0.0, 1.0);
                Ok(Value::Num(x * x * (3.0 - 2.0 * x)))
            }
            "ease_in" => {
                let x = args[0].as_num(l, "ease_in")?.clamp(0.0, 1.0);
                Ok(Value::Num(x * x * x))
            }
            "ease_out" => {
                let x = args[0].as_num(l, "ease_out")?.clamp(0.0, 1.0);
                let inv = 1.0 - x;
                Ok(Value::Num(1.0 - inv * inv * inv))
            }
            "bounce" => {
                let x = args[0].as_num(l, "bounce")?.clamp(0.0, 1.0);
                let n1 = 7.5625;
                let d1 = 2.75;
                let v = if x < 1.0 / d1 {
                    n1 * x * x
                } else if x < 2.0 / d1 {
                    let t = x - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if x < 2.5 / d1 {
                    let t = x - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = x - 2.625 / d1;
                    n1 * t * t + 0.984375
                };
                Ok(Value::Num(v))
            }
            "key" => {
                // key(t0, v0, t1, v1, ...) — smoothstep keyframe curve evaluated at current `t`
                if args.len() < 4 || !args.len().is_multiple_of(2) {
                    return Err(format!("line {}: key(t0, v0, t1, v1, ...) needs even count >= 4", l));
                }
                let cur_t = match self.vars.get("t") {
                    Some(Value::Num(v)) => *v,
                    _ => 0.0,
                };
                let mut pairs: Vec<(f64, f64)> = Vec::with_capacity(args.len() / 2);
                for chunk in args.chunks(2) {
                    pairs.push((chunk[0].as_num(l, "key.t")?, chunk[1].as_num(l, "key.v")?));
                }
                if cur_t <= pairs[0].0 {
                    return Ok(Value::Num(pairs[0].1));
                }
                for w in pairs.windows(2) {
                    let ((t0, v0), (t1, v1)) = (w[0], w[1]);
                    if cur_t <= t1 {
                        let u = ((cur_t - t0) / (t1 - t0).max(1e-9)).clamp(0.0, 1.0);
                        let e = u * u * (3.0 - 2.0 * u);
                        return Ok(Value::Num(v0 + (v1 - v0) * e));
                    }
                }
                Ok(Value::Num(pairs.last().unwrap().1))
            }

            // Primitives
            "bevel_box" => {
                if args.len() < 3 { return Err(format!("line {}: bevel_box(w, d, h, r=0.08) needs 3 args", l)); }
                let r = match kw.get("r") {
                    Some(v) => v.as_num(l, "r")?,
                    None => args.get(3).map(|v| v.as_num(l, "r")).transpose()?.unwrap_or(0.08),
                };
                let mut m = Mesh::bevel_box(args[0].as_num(l, "w")?, args[1].as_num(l, "d")?, args[2].as_num(l, "h")?, r);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("bevel_box", m)))
            }
            "vase" => {
                if args.len() < 4 { return Err(format!("line {}: vase(r_base, r_mid, r_top, h) needs 4 args", l)); }
                let rb = args[0].as_num(l, "r_base")?;
                let rm = args[1].as_num(l, "r_mid")?;
                let rt = args[2].as_num(l, "r_top")?;
                let h = args[3].as_num(l, "h")?;
                let prof = [
                    (rb, 0.0),
                    (rb * 1.05, h * 0.14),
                    (rm, h * 0.42),
                    (rm * 0.92, h * 0.65),
                    (rt * 0.88, h * 0.85),
                    (rt, h),
                ];
                let mut m = Mesh::lathe(&prof, segs_opt(32)?);
                maybe_at(&mut m)?;
                let mut p = Part::new("vase", m);
                p.smooth = true;
                Ok(Value::Part(p))
            }
            "box" => {
                if args.len() < 3 { return Err(format!("line {}: box(w, d, h) needs 3 args", l)); }
                let mut m = Mesh::cuboid(args[0].as_num(l, "w")?, args[1].as_num(l, "d")?, args[2].as_num(l, "h")?);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("box", m)))
            }
            "plane" => {
                let size = if let Some(a) = args.first() { a.as_num(l, "size")? } else { 20.0 };
                let mut m = Mesh::plane(size);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("plane", m)))
            }
            "sphere" => {
                let r = if let Some(a) = args.first() { a.as_num(l, "r")? } else { 0.5 };
                let mut m = Mesh::sphere(r, segs_opt(28)?);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("sphere", m)))
            }
            "cyl" | "cylinder" => {
                let (rb, rt, h) = if args.len() >= 3 {
                    (args[0].as_num(l, "r_bot")?, args[1].as_num(l, "r_top")?, args[2].as_num(l, "h")?)
                } else if args.len() == 2 {
                    let r = args[0].as_num(l, "r")?;
                    (r, r, args[1].as_num(l, "h")?)
                } else {
                    return Err(format!("line {}: cyl(r, h) or cyl(r_bot, r_top, h)", l));
                };
                let mut m = Mesh::cylinder(rb, rt, h, segs_opt(28)?);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("cyl", m)))
            }
            "cone" => {
                if args.len() < 2 { return Err(format!("line {}: cone(r, h) needs 2 args", l)); }
                let mut m = Mesh::cylinder(args[0].as_num(l, "r")?, 0.0, args[1].as_num(l, "h")?, segs_opt(28)?);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("cone", m)))
            }
            "hollow_cyl" => {
                if args.len() < 3 { return Err(format!("line {}: hollow_cyl(r_outer, wall, h) needs 3 args", l)); }
                let mut m = Mesh::hollow_cylinder(args[0].as_num(l, "r_outer")?, args[1].as_num(l, "wall")?, args[2].as_num(l, "h")?, segs_opt(32)?);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("hollow_cyl", m)))
            }
            "torus" => {
                if args.len() < 2 { return Err(format!("line {}: torus(major, minor) needs 2 args", l)); }
                let minor_segs = match kw.get("minor_segs") {
                    Some(v) => v.as_num(l, "minor_segs")?.max(6.0) as usize,
                    None => 14,
                };
                let mut m = Mesh::torus(args[0].as_num(l, "major")?, args[1].as_num(l, "minor")?, segs_opt(28)?, minor_segs);
                maybe_at(&mut m)?;
                Ok(Value::Part(Part::new("torus", m)))
            }

            // Scene directives
            "camera" => {
                if args.len() < 2 { return Err(format!("line {}: camera(pos, target, fov=42)", l)); }
                let pos = args[0].as_vec3(l, "camera.pos")?;
                let target = args[1].as_vec3(l, "camera.target")?;
                let fov = match kw.get("fov") {
                    Some(v) => v.as_num(l, "fov")?,
                    None => 42.0,
                };
                self.scene.camera = SceneCamera { pos, target, fov_deg: fov };
                Ok(Value::Num(0.0))
            }
            "light" => {
                if args.is_empty() { return Err(format!("line {}: light(pos, color=..., intensity=..., radius=...)", l)); }
                let pos = args[0].as_vec3(l, "light.pos")?;
                let color = match kw.get("color") {
                    Some(v) => v.as_vec3(l, "light.color")?,
                    None => Vec3::new(1.0, 0.96, 0.88),
                };
                let intensity = match kw.get("intensity") {
                    Some(v) => v.as_num(l, "intensity")?,
                    None => 18.0,
                };
                let radius = match kw.get("radius") {
                    Some(v) => v.as_num(l, "radius")?,
                    None => 0.4,
                };
                self.scene.lights.push(SceneLight { pos, color, intensity, radius });
                Ok(Value::Num(0.0))
            }
            "sky" => {
                if let Some(v) = kw.get("zenith") { self.scene.sky.zenith = v.as_vec3(l, "zenith")?; }
                if let Some(v) = kw.get("horizon") { self.scene.sky.horizon = v.as_vec3(l, "horizon")?; }
                if let Some(v) = kw.get("ground") { self.scene.sky.ground = v.as_vec3(l, "ground")?; }
                Ok(Value::Num(0.0))
            }
            "render" => {
                if let Some(v) = kw.get("width") { self.scene.render.width = v.as_num(l, "width")?.max(16.0) as u32; }
                if let Some(v) = kw.get("height") { self.scene.render.height = v.as_num(l, "height")?.max(16.0) as u32; }
                if let Some(v) = kw.get("samples") { self.scene.render.samples = v.as_num(l, "samples")?.max(1.0) as u32; }
                if let Some(v) = kw.get("frames") { self.scene.render.frames = v.as_num(l, "frames")?.max(1.0) as u32; }
                if let Some(v) = kw.get("fps") { self.scene.render.fps = v.as_num(l, "fps")?.max(1.0) as u32; }
                if let Some(v) = kw.get("denoise") { self.scene.render.denoise = v.as_num(l, "denoise")? > 0.5; }
                if let Some(v) = kw.get("bloom") { self.scene.render.bloom = v.as_num(l, "bloom")?.clamp(0.0, 2.0) as f32; }
                if let Some(v) = kw.get("motion_blur") { self.scene.render.motion_blur = v.as_num(l, "motion_blur")?.clamp(1.0, 8.0) as u32; }
                Ok(Value::Num(0.0))
            }
            _ => Err(format!("line {}: unknown function '{}'", l, name)),
        }
    }

    fn apply_pipe(
        &mut self,
        lhs: Value,
        op: &str,
        args: Vec<Value>,
        kw: HashMap<String, Value>,
    ) -> Result<Value, String> {
        let l = self.line;
        let mut part = lhs.as_part(l, op)?;
        match op {
            "move" | "translate" => {
                let d = if args.len() == 1 {
                    args[0].as_vec3(l, "move")?
                } else if args.len() >= 3 {
                    Vec3::new(args[0].as_num(l, "dx")?, args[1].as_num(l, "dy")?, args[2].as_num(l, "dz")?)
                } else {
                    return Err(format!("line {}: move(x, y, z)", l));
                };
                part.mesh.translate(d);
            }
            "rot" | "rotate" => {
                if args.len() < 3 { return Err(format!("line {}: rot(rx, ry, rz)", l)); }
                let origin = match kw.get("origin") {
                    Some(v) => v.as_vec3(l, "origin")?,
                    None => Vec3::ZERO,
                };
                part.mesh.rotate_euler_deg(
                    args[0].as_num(l, "rx")?,
                    args[1].as_num(l, "ry")?,
                    args[2].as_num(l, "rz")?,
                    origin,
                );
            }
            "scale" => {
                let s = if args.len() == 1 {
                    let k = args[0].as_num(l, "s")?;
                    Vec3::new(k, k, k)
                } else if args.len() >= 3 {
                    Vec3::new(args[0].as_num(l, "sx")?, args[1].as_num(l, "sy")?, args[2].as_num(l, "sz")?)
                } else {
                    return Err(format!("line {}: scale(s) or scale(sx, sy, sz)", l));
                };
                let origin = match kw.get("origin") {
                    Some(v) => v.as_vec3(l, "origin")?,
                    None => Vec3::ZERO,
                };
                part.mesh.scale(s, origin);
            }
            "mirror" => {
                let ax = args.first().map(|v| v.as_str(l, "mirror")).transpose()?.unwrap_or_else(|| "x".to_string());
                if let Some(c) = ax.chars().next() {
                    part.mesh.mirror(c);
                }
            }
            "array" => {
                if args.len() < 4 { return Err(format!("line {}: array(count, dx, dy, dz)", l)); }
                let count = args[0].as_num(l, "count")?.max(1.0) as usize;
                let step = Vec3::new(args[1].as_num(l, "dx")?, args[2].as_num(l, "dy")?, args[3].as_num(l, "dz")?);
                let base = part.mesh.clone();
                for k in 1..count {
                    let mut copy = base.clone();
                    copy.translate(step.mul(k as f64));
                    part.mesh.append(&copy);
                }
            }
            "radial" => {
                if args.len() < 2 { return Err(format!("line {}: radial(count, radius)", l)); }
                let count = args[0].as_num(l, "count")?.max(1.0) as usize;
                let radius = args[1].as_num(l, "radius")?;
                let base = part.mesh.clone();
                part.mesh = Mesh::new();
                for k in 0..count {
                    let ang = 360.0 * (k as f64 / count as f64);
                    let mut copy = base.clone();
                    copy.translate(Vec3::new(radius, 0.0, 0.0));
                    copy.rotate_euler_deg(0.0, 0.0, ang, Vec3::ZERO);
                    part.mesh.append(&copy);
                }
            }
            "on" => {
                let target = args.first().ok_or_else(|| format!("line {}: on(part_or_z)", l))?;
                match target {
                    Value::Num(z) => part.mesh.ground_to(*z),
                    Value::Part(other) => part.mesh.place_on(&other.mesh),
                    _ => return Err(format!("line {}: on() expects number or part", l)),
                }
            }
            "join" => {
                let other = args.first().ok_or_else(|| format!("line {}: join(other_part)", l))?.as_part(l, "join")?;
                part.mesh.append(&other.mesh);
            }
            "add" | "union" => {
                let other = args.first().ok_or_else(|| format!("line {}: add(other_part)", l))?.as_part(l, "add")?;
                part.mesh = csg_union(&part.mesh, &other.mesh);
            }
            "cut" | "sub" | "subtract" => {
                let other = args.first().ok_or_else(|| format!("line {}: cut(other_part)", l))?.as_part(l, "cut")?;
                part.mesh = csg_subtract(&part.mesh, &other.mesh);
            }
            "intersect" => {
                let other = args.first().ok_or_else(|| format!("line {}: intersect(other_part)", l))?.as_part(l, "intersect")?;
                part.mesh = csg_intersect(&part.mesh, &other.mesh);
            }
            "shell" => {
                let th = args.first().ok_or_else(|| format!("line {}: shell(thickness)", l))?.as_num(l, "thickness")?;
                part.mesh = part.mesh.shell(th);
            }
            "smooth" => {
                part.smooth = true;
                if let Some(deg) = args.first().or_else(|| kw.get("crease_deg")).or_else(|| kw.get("angle")) {
                    part.crease_deg = deg.as_num(l, "crease_deg")?.clamp(0.0, 180.0);
                }
            }
            "mat" => {
                let mut m = if let Some(preset) = args.first() {
                    Material::preset(&preset.as_str(l, "mat")?)
                } else {
                    part.material.clone()
                };
                if let Some(v) = kw.get("color") { m.color = v.as_vec3(l, "color")?; }
                if let Some(v) = kw.get("metallic") { m.metallic = v.as_num(l, "metallic")?.clamp(0.0, 1.0); }
                if let Some(v) = kw.get("roughness") { m.roughness = v.as_num(l, "roughness")?.clamp(0.01, 1.0); }
                if let Some(v) = kw.get("emission") { m.emission = v.as_vec3(l, "emission")?; }
                if let Some(v) = kw.get("transmission") { m.transmission = v.as_num(l, "transmission")?.clamp(0.0, 1.0); }
                if let Some(v) = kw.get("ior") { m.ior = v.as_num(l, "ior")?.clamp(1.0, 3.0); }
                if let Some(v) = kw.get("shader") {
                    m.shader = match v.as_str(l, "shader")?.to_ascii_lowercase().as_str() {
                        "wood" | "walnut" => Shader::Wood,
                        "marble" => Shader::Marble,
                        "checker" | "tile" => Shader::Checker,
                        "brushed" => Shader::Brushed,
                        _ => Shader::Solid,
                    };
                }
                part.material = m;
            }
            _ => return Err(format!("line {}: unknown pipe op '{}'", l, op)),
        }
        Ok(Value::Part(part))
    }
}

/// Evaluate a `.pipe` scene script for a fractional animation frame (supports sub-frame motion blur).
pub fn eval_script_at(source: &str, frame_f: f64, frames: u32, fps: u32) -> Result<Scene, String> {
    let mut vars: HashMap<String, Value> = HashMap::new();
    let fps_f = fps.max(1) as f64;
    vars.insert("pi".to_string(), Value::Num(PI));
    vars.insert("frame".to_string(), Value::Num(frame_f));
    vars.insert("frames".to_string(), Value::Num(frames.max(1) as f64));
    vars.insert("fps".to_string(), Value::Num(fps_f));
    vars.insert("t".to_string(), Value::Num(frame_f / fps_f));

    eval_with_vars(source, vars)
}

/// Evaluate a `.pipe` scene script for a given animation frame context.
pub fn eval_script(source: &str, ctx: &EvalContext) -> Result<Scene, String> {
    eval_script_at(source, ctx.frame as f64, ctx.frames, ctx.fps)
}

fn eval_with_vars(source: &str, mut vars: HashMap<String, Value>) -> Result<Scene, String> {

    let mut scene = Scene {
        parts: Vec::new(),
        camera: SceneCamera::default(),
        lights: Vec::new(),
        sky: SkyConfig::default(),
        render: RenderConfig::default(),
    };

    // Track insertion order of assigned Part variables for deterministic output.
    let mut part_order: Vec<String> = Vec::new();
    let mut seen_parts: HashMap<String, usize> = HashMap::new();

    for (idx, raw_line) in source.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let toks = tokenize(trimmed, idx + 1)?;
        if toks.len() <= 1 {
            continue;
        }
        let assigned_name = if let Tok::Ident(ref n) = toks[0] {
            if toks.get(1) == Some(&Tok::Eq) { Some(n.clone()) } else { None }
        } else {
            None
        };
        let mut p = Parser {
            toks,
            pos: 0,
            line: idx + 1,
            vars: &mut vars,
            scene: &mut scene,
        };
        p.parse_statement()?;
        if let Some(name) = assigned_name {
            if let Some(Value::Part(_)) = vars.get(&name) {
                if !seen_parts.contains_key(&name) {
                    seen_parts.insert(name.clone(), part_order.len());
                    part_order.push(name);
                }
            }
        }
    }

    for name in part_order {
        if let Some(Value::Part(part)) = vars.get(&name) {
            scene.parts.push(part.clone());
        }
    }

    if scene.lights.is_empty() {
        scene.lights.push(SceneLight {
            pos: Vec3::new(3.5, -2.8, 5.2),
            color: Vec3::new(1.0, 0.96, 0.90),
            intensity: 24.0,
            radius: 0.6,
        });
    }

    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_scene_and_animation() {
        let src = r#"
# Test scene
table = box(4, 4, 0.1) | move(0, 0, -0.1) | mat("walnut")
ball = sphere(0.4, segs=16) | on(table) | move(sin(radians(90 * t)), 0, 0) | mat("brass")
camera((3, -3, 2), (0, 0, 0.3), fov=40)
render(width=128, height=72, samples=2, frames=24, fps=24)
"#;
        let s0 = eval_script(src, &EvalContext { frame: 0, frames: 24, fps: 24 }).unwrap();
        let s1 = eval_script(src, &EvalContext { frame: 24, frames: 24, fps: 24 }).unwrap();
        assert_eq!(s0.parts.len(), 2);
        assert!(s0.parts[1].mesh.bbox().min.z.abs() < 1e-6);
        assert!((s1.parts[1].mesh.bbox().center().x - 1.0).abs() < 1e-6);
    }
}
