// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize, Serializer};
use serde_saphyr::{FlowMap, FlowSeq, Tagged};

#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
  pub page: (f32, f32),
  pub elements: Vec<Element>,
}
impl Serialize for Layout {
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = serializer.serialize_map(Some(2))?;
    map.serialize_entry("page", &FlowSeq((SerNum(self.page.0), SerNum(self.page.1))))?;
    map.serialize_entry("elements", &self.elements.iter().map(FlowMap).collect::<Vec<_>>())?;
    map.end()
  }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Element {
  #[serde(serialize_with = "ser_f32")]
  pub x: f32,
  #[serde(serialize_with = "ser_f32")]
  pub y: f32,
  #[serde(default, skip_serializing_if = "is_default")]
  pub anchor: Anchor,
  #[serde(default = "default_scale", skip_serializing_if = "is_default_scale", serialize_with = "ser_pair")]
  pub scale: (f32, f32),
  #[serde(default, skip_serializing_if = "is_default", serialize_with = "ser_f32")]
  pub rotation: f32,
  #[serde(default, skip_serializing_if = "is_default", serialize_with = "ser_pair")]
  pub skew: (f32, f32),
  #[serde(default, skip_serializing_if = "is_default", serialize_with = "ser_opt_f32")]
  pub width: Option<f32>,
  #[serde(default, skip_serializing_if = "is_default", serialize_with = "ser_opt_f32")]
  pub height: Option<f32>,
  pub content: Content,
}

#[derive(Debug, Clone, Deserialize, Default, PartialEq, Copy)]
#[serde(try_from = "(f32, f32)")]
pub struct Anchor {
  pub x: AnchorAxis,
  pub y: AnchorAxis,
}
impl Serialize for Anchor {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    (SerNum(self.x.into()), SerNum(self.y.into())).serialize(serializer)
  }
}

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Copy)]
pub enum AnchorAxis {
  #[default]
  Min,
  Cen,
  Max,
}
impl TryFrom<f32> for AnchorAxis {
  type Error = String;
  fn try_from(value: f32) -> Result<Self, Self::Error> {
    match value {
      0.0 => Ok(AnchorAxis::Min),
      0.5 => Ok(AnchorAxis::Cen),
      1.0 => Ok(AnchorAxis::Max),
      _ => Err("Anchor coordinate value must be one of 0, 0.5, or 1".to_string()),
    }
  }
}
impl TryFrom<(f32, f32)> for Anchor {
  type Error = String;
  fn try_from((x, y): (f32, f32)) -> Result<Self, Self::Error> {
    Ok(Anchor {
      x: x.try_into()?,
      y: y.try_into()?,
    })
  }
}
impl From<AnchorAxis> for f32 {
  fn from(value: AnchorAxis) -> Self {
    match value {
      AnchorAxis::Min => 0.0,
      AnchorAxis::Cen => 0.5,
      AnchorAxis::Max => 1.0,
    }
  }
}
impl From<Anchor> for (f32, f32) {
  fn from(anchor: Anchor) -> Self {
    (anchor.x.into(), anchor.y.into())
  }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum FieldOrLiteral<T> {
  Field(String),
  Literal(T),
}
impl<T> From<T> for FieldOrLiteral<T> {
  fn from(t: T) -> Self {
    FieldOrLiteral::Literal(t)
  }
}

#[derive(Debug, Clone, Deserialize)]
pub enum Content {
  #[serde(rename = "image")]
  Image {
    src: String,
    #[serde(default)]
    fit: ImageFit,
  },
  #[serde(rename = "text")]
  Text(Vec<TextSegment>),
}
#[derive(Serialize)]
struct ImageContent<'a> {
  src: &'a str,
  #[serde(skip_serializing_if = "is_default")]
  fit: ImageFit,
}
impl Serialize for Content {
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    match self {
      Content::Image { src, fit } => Tagged(
        ImageContent { src, fit: *fit },
        Some("!image".into()),
      ).serialize(serializer),
      Content::Text(segments) => Tagged(segments, Some("!text".into())).serialize(serializer),
    }
  }
}
#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Copy)]
#[serde(rename_all = "snake_case")]
pub enum ImageFit {
  #[default]
  Contain,
  Cover,
  Stretch,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TextSegment {
  pub family: Vec<String>,
  #[serde(serialize_with = "ser_f32")]
  pub size: f32,
  #[serde(default, skip_serializing_if = "is_default")]
  pub weight: Weight,
  #[serde(default, skip_serializing_if = "is_default")]
  pub italic: bool,
  #[serde(default, skip_serializing_if = "is_default", serialize_with = "ser_f32")]
  pub tracking: f32,
  #[serde(default = "default_tint", skip_serializing_if = "is_default_tint", serialize_with = "ser_tint")]
  pub tint: FieldOrLiteral<(f32, f32, f32, f32)>,
  pub text: String,
}
#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Copy)]
#[serde(try_from = "f32", into = "i32")]
pub enum Weight {
  Thin,
  ExtraLight,
  Light,
  #[default]
  Regular,
  Medium,
  SemiBold,
  Bold,
  ExtraBold,
  Black,
}
impl TryFrom<f32> for Weight {
  type Error = String;
  fn try_from(value: f32) -> Result<Self, Self::Error> {
    match value {
      100.0 => Ok(Weight::Thin),
      200.0 => Ok(Weight::ExtraLight),
      300.0 => Ok(Weight::Light),
      400.0 => Ok(Weight::Regular),
      500.0 => Ok(Weight::Medium),
      600.0 => Ok(Weight::SemiBold),
      700.0 => Ok(Weight::Bold),
      800.0 => Ok(Weight::ExtraBold),
      900.0 => Ok(Weight::Black),
      _ => Err("Weight value must be one of 100, 200, ..., 900".to_string()),
    }
  }
}
impl Into<i32> for Weight {
  fn into(self) -> i32 {
    match self {
      Weight::Thin => 100,
      Weight::ExtraLight => 200,
      Weight::Light => 300,
      Weight::Regular => 400,
      Weight::Medium => 500,
      Weight::SemiBold => 600,
      Weight::Bold => 700,
      Weight::ExtraBold => 800,
      Weight::Black => 900,
    }
  }
}

// Serialize floating-point numbers, stripping ".0" for integers
struct SerNum(f32);
impl Serialize for SerNum {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    if self.0.fract() == 0.0 && self.0.abs() < 9e15 {
      serializer.serialize_i64(self.0 as i64)
    } else {
      serializer.serialize_f32(self.0)
    }
  }
}
fn ser_f32<S: Serializer>(v: &f32, s: S) -> Result<S::Ok, S::Error> { SerNum(*v).serialize(s) }
fn ser_opt_f32<S: Serializer>(v: &Option<f32>, s: S) -> Result<S::Ok, S::Error> { v.map(SerNum).serialize(s) }
fn ser_pair<S: Serializer>(v: &(f32, f32), s: S) -> Result<S::Ok, S::Error> {
  (SerNum(v.0), SerNum(v.1)).serialize(s)
}
fn ser_tint<S: Serializer>(v: &FieldOrLiteral<(f32, f32, f32, f32)>, s: S) -> Result<S::Ok, S::Error> {
  match v {
    FieldOrLiteral::Field(f) => f.serialize(s),
    FieldOrLiteral::Literal((a, b, c, d)) => (SerNum(*a), SerNum(*b), SerNum(*c), SerNum(*d)).serialize(s),
  }
}

pub fn default_scale() -> (f32, f32) { (1.0, 1.0) }
fn is_default_scale(v: &(f32, f32)) -> bool { *v == default_scale() }
pub fn default_tint() -> FieldOrLiteral<(f32, f32, f32, f32)> { FieldOrLiteral::Literal((0., 0., 0., 1.)) }
fn is_default_tint(v: &FieldOrLiteral<(f32, f32, f32, f32)>) -> bool { *v == default_tint() }

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
  *v == T::default()
}
