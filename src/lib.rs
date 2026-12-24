#![allow(clippy::large_enum_variant, clippy::too_many_arguments)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

use beancount_parser::ast;
use beancount_parser::parse_strict;
use pyderive::*;
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyList;
use pyo3::types::PyModule;
use std::fmt;

pyo3::create_exception!(beancount_ast._ast, ParseError, PyValueError);

#[pymodule(name = "_ast")]
fn _ast(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
  m.add("ParseError", _py.get_type::<ParseError>())?;
  // File container
  m.add_class::<PyFile>()?;
  m.add_class::<PyParseErrorDetail>()?;

  // Core building blocks
  m.add_class::<PySpan>()?;
  m.add_class::<PySpannedStr>()?;
  m.add_class::<PySpannedBool>()?;
  m.add_class::<PyKeyValueString>()?;
  m.add_class::<PyKeyValueUnquotedString>()?;
  m.add_class::<PyKeyValueDate>()?;
  m.add_class::<PyKeyValueBool>()?;
  m.add_class::<PyKeyValueRaw>()?;
  m.add_class::<PyKeyValueNumber>()?;
  m.add_class::<PySpannedKeyValueValue>()?;
  m.add_class::<PyTagsLinks>()?;
  m.add_class::<PyKeyValue>()?;
  m.add_class::<PySpannedBinaryOp>()?;
  m.add_class::<PyNumberMissing>()?;
  m.add_class::<PyNumberLiteral>()?;
  m.add_class::<PyNumberBinary>()?;
  m.add_class::<PyAmount>()?;
  m.add_class::<PyCostAmount>()?;
  m.add_class::<PyCostSpec>()?;
  m.add_class::<PySpannedPriceOperator>()?;
  m.add_class::<PyPosting>()?;
  m.add_class::<PyCustomValue>()?;

  // Directives
  m.add_class::<PyOpen>()?;
  m.add_class::<PyClose>()?;
  m.add_class::<PyBalance>()?;
  m.add_class::<PyPad>()?;
  m.add_class::<PyTransaction>()?;
  m.add_class::<PyCommodity>()?;
  m.add_class::<PyPrice>()?;
  m.add_class::<PyEvent>()?;
  m.add_class::<PyQuery>()?;
  m.add_class::<PyNote>()?;
  m.add_class::<PyDocument>()?;
  m.add_class::<PyCustom>()?;
  m.add_class::<PyOption>()?;
  m.add_class::<PyInclude>()?;
  m.add_class::<PyPlugin>()?;
  m.add_class::<PyPushTag>()?;
  m.add_class::<PyPopTag>()?;
  m.add_class::<PyPushMeta>()?;
  m.add_class::<PyPopMeta>()?;
  m.add_class::<PyComment>()?;
  m.add_class::<PyHeadline>()?;
  m.add_class::<PyRaw>()?;

  // API
  m.add_function(wrap_pyfunction!(parse_string, m)?)?;
  m.add_function(wrap_pyfunction!(parse_file, m)?)?;
  Ok(())
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "ParseErrorDetail", get_all)]
struct PyParseErrorDetail {
  filename: String,
  message: String,
  span: Py<PySpan>,
  start: usize,
  end: usize,
  start_line: usize,
  start_col: usize,
  end_line: usize,
  end_col: usize,
  expected: Vec<String>,
  found: Option<String>,
}

struct RawDebugStr {
  name: &'static str,
  size: usize,
}
impl fmt::Debug for RawDebugStr {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "<{} len={}>", self.name, self.size)
  }
}

#[derive(PyNew)]
#[pyclass(module = "beancount_ast._ast", name = "File", get_all)]
struct PyFile {
  filename: String,
  content: String,
  directives: Vec<Py<PyAny>>, // mixed directive types
}

impl fmt::Debug for PyFile {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("File")
      .field("filename", &self.filename)
      .field(
        "content",
        &RawDebugStr {
          name: "string",
          size: self.content.len(),
        },
      )
      .field(
        "directives",
        &RawDebugStr {
          name: "directives",
          size: self.directives.len(),
        },
      )
      .finish()
  }
}

#[pymethods]
impl PyFile {
  fn __repr__(&self) -> String {
    format!("{:?}", self)
  }

  fn __str__(&self) -> String {
    self.__repr__()
  }
}

#[derive(PartialEq, Eq, Hash, PyNew, PyRepr, PyStr, PyEq)]
#[pyclass(module = "beancount_ast._ast", name = "Span", get_all)]
struct PySpan {
  start: usize,
  end: usize,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "SpannedStr", get_all)]
struct PySpannedStr {
  span: Py<PySpan>,
  file: Py<PyFile>,
  content: String,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "SpannedBool", get_all)]
struct PySpannedBool {
  span: Py<PySpan>,
  file: Py<PyFile>,
  content: bool,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValueString", get_all)]
struct PyKeyValueString {
  content: String,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(
  module = "beancount_ast._ast",
  name = "KeyValueUnquotedString",
  get_all
)]
struct PyKeyValueUnquotedString {
  content: String,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValueDate", get_all)]
struct PyKeyValueDate {
  content: String,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValueBool", get_all)]
struct PyKeyValueBool {
  content: bool,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValueRaw", get_all)]
struct PyKeyValueRaw {
  content: String,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValueNumber", get_all)]
struct PyKeyValueNumber {
  raw: String,
  content: Py<PyAny>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "SpannedKeyValueValue", get_all)]
struct PySpannedKeyValueValue {
  span: Py<PySpan>,
  file: Py<PyFile>,
  content: Py<PyAny>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "TagsLinks", get_all)]
struct PyTagsLinks {
  tags_links: Vec<Py<PySpannedStr>>,
  comment: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "KeyValue", get_all)]
struct PyKeyValue {
  span: Py<PySpan>,
  file: Py<PyFile>,
  key: Py<PySpannedStr>,
  value: Option<Py<PySpannedKeyValueValue>>,
  comment: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "SpannedBinaryOp", get_all)]
struct PySpannedBinaryOp {
  span: Py<PySpan>,
  file: Py<PyFile>,
  content: Py<PyAny>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "NumberMissing", get_all)]
struct PyNumberMissing {
  span: Py<PySpan>,
  file: Py<PyFile>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "NumberLiteral", get_all)]
struct PyNumberLiteral {
  span: Py<PySpan>,
  file: Py<PyFile>,
  literal: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "NumberBinary", get_all)]
struct PyNumberBinary {
  span: Py<PySpan>,
  file: Py<PyFile>,
  left: Py<PyAny>,
  op: Py<PySpannedBinaryOp>,
  right: Py<PyAny>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Amount", get_all)]
struct PyAmount {
  raw: Py<PySpannedStr>,
  number: Py<PyAny>,
  currency: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "CostAmount", get_all)]
struct PyCostAmount {
  per: Option<Py<PyAny>>,
  total: Option<Py<PyAny>>,
  currency: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "CostSpec", get_all)]
struct PyCostSpec {
  raw: Py<PySpannedStr>,
  amount: Option<Py<PyCostAmount>>,
  date: Option<Py<PySpannedStr>>,
  label: Option<Py<PySpannedStr>>,
  merge: Option<Py<PySpannedBool>>,
  is_total: Py<PySpannedBool>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "SpannedPriceOperator", get_all)]
struct PySpannedPriceOperator {
  span: Py<PySpan>,
  file: Py<PyFile>,
  content: Py<PyAny>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Posting", get_all)]
struct PyPosting {
  span: Py<PySpan>,
  file: Py<PyFile>,
  opt_flag: Option<Py<PySpannedStr>>,
  account: Py<PySpannedStr>,
  amount: Option<Py<PyAmount>>,
  cost_spec: Option<Py<PyCostSpec>>,
  price_operator: Option<Py<PySpannedPriceOperator>>,
  price_annotation: Option<Py<PyAmount>>,
  comment: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "CustomValue", get_all)]
struct PyCustomValue {
  raw: Py<PySpannedStr>,
  kind: Py<PyAny>,
  number: Option<Py<PyAny>>,
  amount: Option<Py<PyAmount>>,
}

// --- Directives ---

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Open", get_all)]
struct PyOpen {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  currencies: Vec<Py<PySpannedStr>>,
  opt_booking: Option<Py<PySpannedStr>>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Close", get_all)]
struct PyClose {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Balance", get_all)]
struct PyBalance {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  amount: Py<PyAmount>,
  tolerance: Option<Py<PySpannedStr>>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Pad", get_all)]
struct PyPad {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  from_account: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Transaction", get_all)]
struct PyTransaction {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  txn: Option<Py<PySpannedStr>>,
  payee: Option<Py<PySpannedStr>>,
  narration: Option<Py<PySpannedStr>>,
  tags_links: Option<Vec<Py<PySpannedStr>>>,
  tags: Vec<Py<PySpannedStr>>,
  links: Vec<Py<PySpannedStr>>,
  comment: Option<Py<PySpannedStr>>,
  body: Vec<Py<PyAny>>,
  postings: Vec<Py<PyPosting>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Commodity", get_all)]
struct PyCommodity {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  currency: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Price", get_all)]
struct PyPrice {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  currency: Py<PySpannedStr>,
  amount: Py<PyAmount>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Event", get_all)]
struct PyEvent {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  event_type: Py<PySpannedStr>,
  desc: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Query", get_all)]
struct PyQuery {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  name: Py<PySpannedStr>,
  query: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Note", get_all)]
struct PyNote {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  note: Py<PySpannedStr>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Document", get_all)]
struct PyDocument {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  account: Py<PySpannedStr>,
  filename: Py<PySpannedStr>,
  tags_links: Option<Vec<Py<PySpannedStr>>>,
  tags: Vec<Py<PySpannedStr>>,
  links: Vec<Py<PySpannedStr>>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Custom", get_all)]
struct PyCustom {
  span: Py<PySpan>,
  file: Py<PyFile>,
  date: Py<PySpannedStr>,
  name: Py<PySpannedStr>,
  values: Vec<Py<PyCustomValue>>,
  comment: Option<Py<PySpannedStr>>,
  key_values: Vec<Py<PyAny>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Option", get_all)]
struct PyOption {
  span: Py<PySpan>,
  file: Py<PyFile>,
  key: Py<PySpannedStr>,
  value: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Include", get_all)]
struct PyInclude {
  span: Py<PySpan>,
  file: Py<PyFile>,
  filename: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Plugin", get_all)]
struct PyPlugin {
  span: Py<PySpan>,
  file: Py<PyFile>,
  name: Py<PySpannedStr>,
  config: Option<Py<PySpannedStr>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "PushTag", get_all)]
struct PyPushTag {
  span: Py<PySpan>,
  file: Py<PyFile>,
  tag: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "PopTag", get_all)]
struct PyPopTag {
  span: Py<PySpan>,
  file: Py<PyFile>,
  tag: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "PushMeta", get_all)]
struct PyPushMeta {
  span: Py<PySpan>,
  file: Py<PyFile>,
  key: Py<PySpannedStr>,
  value: Option<Py<PySpannedKeyValueValue>>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "PopMeta", get_all)]
struct PyPopMeta {
  span: Py<PySpan>,
  file: Py<PyFile>,
  key: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Comment", get_all)]
struct PyComment {
  span: Py<PySpan>,
  file: Py<PyFile>,
  text: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Headline", get_all)]
struct PyHeadline {
  span: Py<PySpan>,
  file: Py<PyFile>,
  text: Py<PySpannedStr>,
}

#[derive(PyNew, PyRepr, PyStr)]
#[pyclass(module = "beancount_ast._ast", name = "Raw", get_all)]
struct PyRaw {
  span: Py<PySpan>,
  file: Py<PyFile>,
  text: String,
}

// --- Conversions ---

fn span_to_py(py: Python<'_>, span: ast::Span) -> PyResult<Py<PySpan>> {
  Py::new(
    py,
    PySpan {
      start: span.start,
      end: span.end,
    },
  )
}

fn spanned_str_to_py(
  py: Python<'_>,
  ws: ast::WithSpan<&str>,
  file: &Py<PyFile>,
) -> PyResult<Py<PySpannedStr>> {
  let span = span_to_py(py, ws.span)?;
  Py::new(
    py,
    PySpannedStr {
      span,
      file: file.clone_ref(py),
      content: ws.content.to_owned(),
    },
  )
}

fn spanned_bool_to_py(
  py: Python<'_>,
  ws: ast::WithSpan<bool>,
  file: &Py<PyFile>,
) -> PyResult<Py<PySpannedBool>> {
  let span = span_to_py(py, ws.span)?;
  Py::new(
    py,
    PySpannedBool {
      span,
      file: file.clone_ref(py),
      content: ws.content,
    },
  )
}

struct EnumClasses {
  binary_op: Py<PyAny>,
  price_operator: Py<PyAny>,
  custom_value_kind: Py<PyAny>,
}

static ENUM_CLASSES: PyOnceLock<EnumClasses> = PyOnceLock::new();

fn enum_classes(py: Python<'_>) -> PyResult<&'static EnumClasses> {
  ENUM_CLASSES.get_or_try_init(py, || {
    let module = py.import("beancount_ast._enums")?;
    Ok(EnumClasses {
      binary_op: module.getattr("BinaryOp")?.unbind(),
      price_operator: module.getattr("PriceOperator")?.unbind(),
      custom_value_kind: module.getattr("CustomValueKind")?.unbind(),
    })
  })
}

fn enum_member(py: Python<'_>, class: &Py<PyAny>, name: &str) -> PyResult<Py<PyAny>> {
  Ok(class.bind(py).getattr(name)?.unbind())
}

fn binary_op_to_py(py: Python<'_>, op: ast::BinaryOp) -> PyResult<Py<PyAny>> {
  let name = match op {
    ast::BinaryOp::Add => "Add",
    ast::BinaryOp::Sub => "Sub",
    ast::BinaryOp::Mul => "Mul",
    ast::BinaryOp::Div => "Div",
  };
  enum_member(py, &enum_classes(py)?.binary_op, name)
}

fn price_operator_to_py(py: Python<'_>, op: ast::PriceOperator) -> PyResult<Py<PyAny>> {
  let name = match op {
    ast::PriceOperator::PerUnit => "PerUnit",
    ast::PriceOperator::Total => "Total",
  };
  enum_member(py, &enum_classes(py)?.price_operator, name)
}

fn custom_value_kind_to_py(
  py: Python<'_>,
  kind: ast::CustomValueKind,
) -> PyResult<Py<PyAny>> {
  let name = match kind {
    ast::CustomValueKind::String => "String",
    ast::CustomValueKind::Date => "Date",
    ast::CustomValueKind::Bool => "Bool",
    ast::CustomValueKind::Amount => "Amount",
    ast::CustomValueKind::Number => "Number",
    ast::CustomValueKind::Account => "Account",
  };
  enum_member(py, &enum_classes(py)?.custom_value_kind, name)
}

fn key_value_value_to_py(
  py: Python<'_>,
  v: ast::KeyValueValue<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyAny>> {
  match v {
    ast::KeyValueValue::Bool(b) => {
      Py::new(py, PyKeyValueBool { content: b })?.into_py_any(py)
    }
    ast::KeyValueValue::String(s) => Py::new(
      py,
      PyKeyValueString {
        content: s.to_owned(),
      },
    )?
    .into_py_any(py),
    ast::KeyValueValue::UnquotedString(s) => Py::new(
      py,
      PyKeyValueUnquotedString {
        content: s.to_owned(),
      },
    )?
    .into_py_any(py),
    ast::KeyValueValue::Date(s) => Py::new(
      py,
      PyKeyValueDate {
        content: s.to_owned(),
      },
    )?
    .into_py_any(py),
    ast::KeyValueValue::Raw(s) => Py::new(
      py,
      PyKeyValueRaw {
        content: s.to_owned(),
      },
    )?
    .into_py_any(py),
    ast::KeyValueValue::Number { raw, expr } => Py::new(
      py,
      PyKeyValueNumber {
        raw: raw.to_owned(),
        content: number_expr_to_py(py, expr, file)?,
      },
    )?
    .into_py_any(py),
  }
}

fn spanned_key_value_value_to_py(
  py: Python<'_>,
  ws: ast::WithSpan<ast::KeyValueValue<'_>>,
  file: &Py<PyFile>,
) -> PyResult<Py<PySpannedKeyValueValue>> {
  let span = span_to_py(py, ws.span)?;
  let content = key_value_value_to_py(py, ws.content, file)?;
  Py::new(
    py,
    PySpannedKeyValueValue {
      span,
      file: file.clone_ref(py),
      content,
    },
  )
}

fn key_value_to_py(
  py: Python<'_>,
  kv: ast::KeyValue<'_>,
  comment: Option<Py<PySpannedStr>>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyKeyValue>> {
  let span = span_to_py(py, kv.span)?;
  let key = spanned_str_to_py(py, kv.key, file)?;
  let value = match kv.value {
    Some(v) => Some(spanned_key_value_value_to_py(py, v, file)?),
    None => None,
  };

  Py::new(
    py,
    PyKeyValue {
      span,
      file: file.clone_ref(py),
      key,
      value,
      comment,
    },
  )
}

fn comment_to_py(
  py: Python<'_>,
  c: ast::Comment<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyComment>> {
  let span = span_to_py(py, c.span)?;
  let text = spanned_str_to_py(py, c.text, file)?;
  Py::new(
    py,
    PyComment {
      span,
      file: file.clone_ref(py),
      text,
    },
  )
}

fn optional_comment_to_py(
  py: Python<'_>,
  comment: Option<ast::WithSpan<&str>>,
  file: &Py<PyFile>,
) -> PyResult<Option<Py<PySpannedStr>>> {
  match comment {
    Some(c) => Ok(Some(spanned_str_to_py(py, c, file)?)),
    None => Ok(None),
  }
}

fn commented_key_value_to_py(
  py: Python<'_>,
  line: ast::WithOptionalComment<'_, ast::KeyValue<'_>>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyKeyValue>> {
  let comment = optional_comment_to_py(py, line.comment, file)?;
  key_value_to_py(py, line.content, comment, file)
}

fn metadata_item_to_py(
  py: Python<'_>,
  item: ast::MetadataItem<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyAny>> {
  match item {
    ast::MetadataItem::KeyValue(line) => {
      commented_key_value_to_py(py, line, file)?.into_py_any(py)
    }
    ast::MetadataItem::Comment(c) => comment_to_py(py, c, file)?.into_py_any(py),
  }
}

fn transaction_body_to_py(
  py: Python<'_>,
  item: ast::TransactionBody<'_>,
  file: &Py<PyFile>,
) -> PyResult<(Py<PyAny>, Option<Py<PyPosting>>)> {
  match item {
    ast::TransactionBody::Posting(line) => {
      let comment = optional_comment_to_py(py, line.comment, file)?;
      let posting = posting_to_py(py, line.content, comment, file)?;
      let posting_ref = posting.clone_ref(py);
      Ok((posting.into_py_any(py)?, Some(posting_ref)))
    }
    ast::TransactionBody::KeyValue(line) => Ok((
      commented_key_value_to_py(py, line, file)?.into_py_any(py)?,
      None,
    )),
    ast::TransactionBody::TagsLinks(line) => {
      let comment = optional_comment_to_py(py, line.comment, file)?;
      let tags_links = line
        .content
        .into_iter()
        .map(|s| spanned_str_to_py(py, s, file))
        .collect::<PyResult<Vec<_>>>()?;
      let body = Py::new(
        py,
        PyTagsLinks {
          tags_links,
          comment,
        },
      )?;
      Ok((body.into_py_any(py)?, None))
    }
    ast::TransactionBody::Comment(c) => {
      Ok((comment_to_py(py, c, file)?.into_py_any(py)?, None))
    }
  }
}

fn spanned_binary_op_to_py(
  py: Python<'_>,
  ws: ast::WithSpan<ast::BinaryOp>,
  file: &Py<PyFile>,
) -> PyResult<Py<PySpannedBinaryOp>> {
  let span = span_to_py(py, ws.span)?;
  let content = binary_op_to_py(py, ws.content)?;
  Py::new(
    py,
    PySpannedBinaryOp {
      span,
      file: file.clone_ref(py),
      content,
    },
  )
}

fn number_expr_to_py(
  py: Python<'_>,
  expr: ast::NumberExpr<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyAny>> {
  match expr {
    ast::NumberExpr::Missing { span } => {
      let span = span_to_py(py, span)?;
      Py::new(
        py,
        PyNumberMissing {
          span,
          file: file.clone_ref(py),
        },
      )?
      .into_py_any(py)
    }
    ast::NumberExpr::Literal(ws) => {
      let span = span_to_py(py, ws.span)?;
      let literal = spanned_str_to_py(py, ws, file)?;
      Py::new(
        py,
        PyNumberLiteral {
          span,
          file: file.clone_ref(py),
          literal,
        },
      )?
      .into_py_any(py)
    }
    ast::NumberExpr::Binary {
      span,
      left,
      op,
      right,
    } => {
      let span = span_to_py(py, span)?;
      let left = number_expr_to_py(py, *left, file)?;
      let op = spanned_binary_op_to_py(py, op, file)?;
      let right = number_expr_to_py(py, *right, file)?;
      Py::new(
        py,
        PyNumberBinary {
          span,
          file: file.clone_ref(py),
          left,
          op,
          right,
        },
      )?
      .into_py_any(py)
    }
  }
}

fn amount_to_py(
  py: Python<'_>,
  amt: ast::Amount<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyAmount>> {
  let raw = spanned_str_to_py(py, amt.raw, file)?;
  let number = number_expr_to_py(py, amt.number, file)?;
  let currency = match amt.currency {
    Some(c) => Some(spanned_str_to_py(py, c, file)?),
    None => None,
  };
  Py::new(
    py,
    PyAmount {
      raw,
      number,
      currency,
    },
  )
}

fn cost_amount_to_py(
  py: Python<'_>,
  ca: ast::CostAmount<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyCostAmount>> {
  let per = match ca.per {
    Some(p) => Some(number_expr_to_py(py, p, file)?),
    None => None,
  };
  let total = match ca.total {
    Some(t) => Some(number_expr_to_py(py, t, file)?),
    None => None,
  };
  let currency = match ca.currency {
    Some(c) => Some(spanned_str_to_py(py, c, file)?),
    None => None,
  };
  Py::new(
    py,
    PyCostAmount {
      per,
      total,
      currency,
    },
  )
}

fn cost_spec_to_py(
  py: Python<'_>,
  cs: ast::CostSpec<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyCostSpec>> {
  let raw = spanned_str_to_py(py, cs.raw, file)?;
  let amount = match cs.amount {
    Some(a) => Some(cost_amount_to_py(py, a, file)?),
    None => None,
  };
  let date = match cs.date {
    Some(d) => Some(spanned_str_to_py(py, d, file)?),
    None => None,
  };
  let label = match cs.label {
    Some(l) => Some(spanned_str_to_py(py, l, file)?),
    None => None,
  };
  let merge = match cs.merge {
    Some(m) => Some(spanned_bool_to_py(py, m, file)?),
    None => None,
  };
  let is_total = spanned_bool_to_py(py, cs.is_total, file)?;
  Py::new(
    py,
    PyCostSpec {
      raw,
      amount,
      date,
      label,
      merge,
      is_total,
    },
  )
}

fn spanned_price_operator_to_py(
  py: Python<'_>,
  ws: ast::WithSpan<ast::PriceOperator>,
  file: &Py<PyFile>,
) -> PyResult<Py<PySpannedPriceOperator>> {
  let span = span_to_py(py, ws.span)?;
  let content = price_operator_to_py(py, ws.content)?;
  Py::new(
    py,
    PySpannedPriceOperator {
      span,
      file: file.clone_ref(py),
      content,
    },
  )
}

fn posting_to_py(
  py: Python<'_>,
  p: ast::Posting<'_>,
  comment: Option<Py<PySpannedStr>>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyPosting>> {
  let span = span_to_py(py, p.span)?;
  let opt_flag = match p.opt_flag {
    Some(f) => Some(spanned_str_to_py(py, f, file)?),
    None => None,
  };
  let account = spanned_str_to_py(py, p.account, file)?;
  let amount = match p.amount {
    Some(a) => Some(amount_to_py(py, a, file)?),
    None => None,
  };
  let cost_spec = match p.cost_spec {
    Some(cs) => Some(cost_spec_to_py(py, cs, file)?),
    None => None,
  };
  let price_operator = match p.price_operator {
    Some(po) => Some(spanned_price_operator_to_py(py, po, file)?),
    None => None,
  };
  let price_annotation = match p.price_annotation {
    Some(pa) => Some(amount_to_py(py, pa, file)?),
    None => None,
  };

  Py::new(
    py,
    PyPosting {
      span,
      file: file.clone_ref(py),
      opt_flag,
      account,
      amount,
      cost_spec,
      price_operator,
      price_annotation,
      comment,
    },
  )
}

fn custom_value_to_py(
  py: Python<'_>,
  v: ast::CustomValue<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyCustomValue>> {
  let raw = spanned_str_to_py(py, v.raw, file)?;
  let kind = custom_value_kind_to_py(py, v.kind)?;
  let number = match v.number {
    Some(n) => Some(number_expr_to_py(py, n, file)?),
    None => None,
  };
  let amount = match v.amount {
    Some(a) => Some(amount_to_py(py, a, file)?),
    None => None,
  };
  Py::new(
    py,
    PyCustomValue {
      raw,
      kind,
      number,
      amount,
    },
  )
}

fn directive_to_py(
  py: Python<'_>,
  d: ast::Directive<'_>,
  file: &Py<PyFile>,
) -> PyResult<Py<PyAny>> {
  let obj: Py<PyAny> = match d {
    ast::Directive::Open(o) => {
      let span = span_to_py(py, o.span)?;
      let date = spanned_str_to_py(py, o.date, file)?;
      let account = spanned_str_to_py(py, o.account, file)?;
      let currencies = o
        .currencies
        .into_iter()
        .map(|c| spanned_str_to_py(py, c, file))
        .collect::<PyResult<Vec<_>>>()?;
      let opt_booking = match o.opt_booking {
        Some(b) => Some(spanned_str_to_py(py, b, file)?),
        None => None,
      };
      let comment = match o.comment {
        Some(c) => Some(spanned_str_to_py(py, c, file)?),
        None => None,
      };
      let key_values = o
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;

      PyOpen {
        span,
        file: file.clone_ref(py),
        date,
        account,
        currencies,
        opt_booking,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Close(c) => {
      let span = span_to_py(py, c.span)?;
      let date = spanned_str_to_py(py, c.date, file)?;
      let account = spanned_str_to_py(py, c.account, file)?;
      let comment = match c.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = c
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyClose {
        span,
        file: file.clone_ref(py),
        date,
        account,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Balance(b) => {
      let span = span_to_py(py, b.span)?;
      let date = spanned_str_to_py(py, b.date, file)?;
      let account = spanned_str_to_py(py, b.account, file)?;
      let amount = amount_to_py(py, b.amount, file)?;
      let tolerance = match b.tolerance {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let comment = match b.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = b
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyBalance {
        span,
        file: file.clone_ref(py),
        date,
        account,
        amount,
        tolerance,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Pad(p) => {
      let span = span_to_py(py, p.span)?;
      let date = spanned_str_to_py(py, p.date, file)?;
      let account = spanned_str_to_py(py, p.account, file)?;
      let from_account = spanned_str_to_py(py, p.from_account, file)?;
      let comment = match p.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = p
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyPad {
        span,
        file: file.clone_ref(py),
        date,
        account,
        from_account,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Transaction(t) => {
      let span = span_to_py(py, t.span)?;
      let date = spanned_str_to_py(py, t.date, file)?;
      let txn = match t.txn {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let payee = match t.payee {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let narration = match t.narration {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let tags_links = match t.tags_links {
        Some(values) => Some(
          values
            .into_iter()
            .map(|s| spanned_str_to_py(py, s, file))
            .collect::<PyResult<Vec<_>>>()?,
        ),
        None => None,
      };
      let tags = t
        .tags
        .into_iter()
        .map(|s| spanned_str_to_py(py, s, file))
        .collect::<PyResult<Vec<_>>>()?;
      let links = t
        .links
        .into_iter()
        .map(|s| spanned_str_to_py(py, s, file))
        .collect::<PyResult<Vec<_>>>()?;
      let comment = match t.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let mut body = Vec::with_capacity(t.body.len());
      let mut postings = Vec::new();
      for item in t.body {
        let (body_item, posting) = transaction_body_to_py(py, item, file)?;
        body.push(body_item);
        if let Some(posting) = posting {
          postings.push(posting);
        }
      }

      PyTransaction {
        span,
        file: file.clone_ref(py),
        date,
        txn,
        payee,
        narration,
        tags_links,
        tags,
        links,
        comment,
        body,
        postings,
      }
      .into_py_any(py)?
    }
    ast::Directive::Commodity(c) => {
      let span = span_to_py(py, c.span)?;
      let date = spanned_str_to_py(py, c.date, file)?;
      let currency = spanned_str_to_py(py, c.currency, file)?;
      let comment = match c.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = c
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyCommodity {
        span,
        file: file.clone_ref(py),
        date,
        currency,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Price(p) => {
      let span = span_to_py(py, p.span)?;
      let date = spanned_str_to_py(py, p.date, file)?;
      let currency = spanned_str_to_py(py, p.currency, file)?;
      let amount = amount_to_py(py, p.amount, file)?;
      let comment = match p.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = p
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyPrice {
        span,
        file: file.clone_ref(py),
        date,
        currency,
        amount,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Event(e) => {
      let span = span_to_py(py, e.span)?;
      let date = spanned_str_to_py(py, e.date, file)?;
      let event_type = spanned_str_to_py(py, e.event_type, file)?;
      let desc = spanned_str_to_py(py, e.desc, file)?;
      let comment = match e.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = e
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyEvent {
        span,
        file: file.clone_ref(py),
        date,
        event_type,
        desc,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Query(q) => {
      let span = span_to_py(py, q.span)?;
      let date = spanned_str_to_py(py, q.date, file)?;
      let name = spanned_str_to_py(py, q.name, file)?;
      let query = spanned_str_to_py(py, q.query, file)?;
      let comment = match q.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = q
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyQuery {
        span,
        file: file.clone_ref(py),
        date,
        name,
        query,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Note(n) => {
      let span = span_to_py(py, n.span)?;
      let date = spanned_str_to_py(py, n.date, file)?;
      let account = spanned_str_to_py(py, n.account, file)?;
      let note = spanned_str_to_py(py, n.note, file)?;
      let comment = match n.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = n
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyNote {
        span,
        file: file.clone_ref(py),
        date,
        account,
        note,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Document(d) => {
      let span = span_to_py(py, d.span)?;
      let date = spanned_str_to_py(py, d.date, file)?;
      let account = spanned_str_to_py(py, d.account, file)?;
      let filename = spanned_str_to_py(py, d.filename, file)?;
      let tags_links = match d.tags_links {
        Some(values) => Some(
          values
            .into_iter()
            .map(|s| spanned_str_to_py(py, s, file))
            .collect::<PyResult<Vec<_>>>()?,
        ),
        None => None,
      };
      let tags = d
        .tags
        .into_iter()
        .map(|s| spanned_str_to_py(py, s, file))
        .collect::<PyResult<Vec<_>>>()?;
      let links = d
        .links
        .into_iter()
        .map(|s| spanned_str_to_py(py, s, file))
        .collect::<PyResult<Vec<_>>>()?;
      let comment = match d.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = d
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyDocument {
        span,
        file: file.clone_ref(py),
        date,
        account,
        filename,
        tags_links,
        tags,
        links,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Custom(c) => {
      let span = span_to_py(py, c.span)?;
      let date = spanned_str_to_py(py, c.date, file)?;
      let name = spanned_str_to_py(py, c.name, file)?;
      let values = c
        .values
        .into_iter()
        .map(|v| custom_value_to_py(py, v, file))
        .collect::<PyResult<Vec<_>>>()?;
      let comment = match c.comment {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      let key_values = c
        .key_values
        .into_iter()
        .map(|item| metadata_item_to_py(py, item, file))
        .collect::<PyResult<Vec<_>>>()?;
      PyCustom {
        span,
        file: file.clone_ref(py),
        date,
        name,
        values,
        comment,
        key_values,
      }
      .into_py_any(py)?
    }
    ast::Directive::Option(o) => {
      let span = span_to_py(py, o.span)?;
      let key = spanned_str_to_py(py, o.key, file)?;
      let value = spanned_str_to_py(py, o.value, file)?;
      PyOption {
        span,
        file: file.clone_ref(py),
        key,
        value,
      }
      .into_py_any(py)?
    }
    ast::Directive::Include(i) => {
      let span = span_to_py(py, i.span)?;
      let filename = spanned_str_to_py(py, i.filename, file)?;
      PyInclude {
        span,
        file: file.clone_ref(py),
        filename,
      }
      .into_py_any(py)?
    }
    ast::Directive::Plugin(p) => {
      let span = span_to_py(py, p.span)?;
      let name = spanned_str_to_py(py, p.name, file)?;
      let config = match p.config {
        Some(v) => Some(spanned_str_to_py(py, v, file)?),
        None => None,
      };
      PyPlugin {
        span,
        file: file.clone_ref(py),
        name,
        config,
      }
      .into_py_any(py)?
    }
    ast::Directive::PushTag(t) => {
      let span = span_to_py(py, t.span)?;
      let tag = spanned_str_to_py(py, t.tag, file)?;
      PyPushTag {
        span,
        file: file.clone_ref(py),
        tag,
      }
      .into_py_any(py)?
    }
    ast::Directive::PopTag(t) => {
      let span = span_to_py(py, t.span)?;
      let tag = spanned_str_to_py(py, t.tag, file)?;
      PyPopTag {
        span,
        file: file.clone_ref(py),
        tag,
      }
      .into_py_any(py)?
    }
    ast::Directive::PushMeta(pm) => {
      let span = span_to_py(py, pm.span)?;
      let key = spanned_str_to_py(py, pm.key, file)?;
      let value = match pm.value {
        Some(v) => Some(spanned_key_value_value_to_py(py, v, file)?),
        None => None,
      };
      PyPushMeta {
        span,
        file: file.clone_ref(py),
        key,
        value,
      }
      .into_py_any(py)?
    }
    ast::Directive::PopMeta(pm) => {
      let span = span_to_py(py, pm.span)?;
      let key = spanned_str_to_py(py, pm.key, file)?;
      PyPopMeta {
        span,
        file: file.clone_ref(py),
        key,
      }
      .into_py_any(py)?
    }
    ast::Directive::Comment(c) => {
      let span = span_to_py(py, c.span)?;
      let text = spanned_str_to_py(py, c.text, file)?;
      PyComment {
        span,
        file: file.clone_ref(py),
        text,
      }
      .into_py_any(py)?
    }
    ast::Directive::Headline(h) => {
      let span = span_to_py(py, h.span)?;
      let text = spanned_str_to_py(py, h.text, file)?;
      PyHeadline {
        span,
        file: file.clone_ref(py),
        text,
      }
      .into_py_any(py)?
    }
    ast::Directive::Raw(r) => {
      let span = span_to_py(py, r.span)?;
      PyRaw {
        span,
        file: file.clone_ref(py),
        text: r.text.to_owned(),
      }
      .into_py_any(py)?
    }
  };

  Ok(obj)
}

// --- Dump helpers ---
fn slice_by_span(source: &str, start: usize, end: usize) -> PyResult<String> {
  if start > end {
    return Err(PyValueError::new_err(format!(
      "invalid span: start {} > end {}",
      start, end
    )));
  }

  let len = source.len();
  if end > len {
    return Err(PyValueError::new_err(format!(
      "span end {} exceeds source length {}",
      end, len
    )));
  }

  if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
    return Err(PyValueError::new_err(
      "span boundaries are not aligned to char boundaries",
    ));
  }

  Ok(source[start..end].to_owned())
}

fn dump_span_from_file(
  py: Python<'_>,
  file: &Py<PyFile>,
  span: &PySpan,
) -> PyResult<String> {
  let file_ref = file.bind(py);
  let file_borrow = file_ref.borrow();
  slice_by_span(&file_borrow.content, span.start, span.end)
}

fn span_from_offsets(py: Python<'_>, start: usize, end: usize) -> PyResult<Py<PySpan>> {
  Py::new(py, PySpan { start, end })
}

fn offset_to_line_col(source: &str, offset: usize) -> (usize, usize) {
  let mut line = 1usize;
  let mut col = 1usize;
  for (idx, ch) in source.char_indices() {
    if idx >= offset {
      break;
    }
    if ch == '\n' {
      line += 1;
      col = 1;
    } else {
      col += 1;
    }
  }
  (line, col)
}

macro_rules! impl_dump_via_span_field {
    ($($ty:ident),* $(,)?) => {
        $(
            #[pymethods]
            impl $ty {
                fn dump(&self, py: Python<'_>) -> PyResult<String> {
                    let span = self.span.bind(py).borrow();
                    dump_span_from_file(py, &self.file, &span)
                }
            }
        )*
    };
}

impl_dump_via_span_field!(
  PySpannedStr,
  PySpannedBool,
  PySpannedKeyValueValue,
  PySpannedBinaryOp,
  PyNumberMissing,
  PyNumberLiteral,
  PyNumberBinary,
  PyKeyValue,
  PyPosting,
  PyOpen,
  PyClose,
  PyBalance,
  PyPad,
  PyTransaction,
  PyCommodity,
  PyPrice,
  PyEvent,
  PyQuery,
  PyNote,
  PyDocument,
  PyCustom,
  PyOption,
  PyInclude,
  PyPlugin,
  PyPushTag,
  PyPopTag,
  PyPushMeta,
  PyPopMeta,
  PyComment,
  PyHeadline,
  PyRaw,
  PySpannedPriceOperator,
);

#[pymethods]
impl PyAmount {
  fn dump(&self, py: Python<'_>) -> PyResult<String> {
    let raw = self.raw.bind(py);
    let raw = raw.borrow();
    let span = raw.span.bind(py).borrow();
    dump_span_from_file(py, &raw.file, &span)
  }
}

#[pymethods]
impl PyCostSpec {
  fn dump(&self, py: Python<'_>) -> PyResult<String> {
    let raw = self.raw.bind(py);
    let raw = raw.borrow();
    let span = raw.span.bind(py).borrow();
    dump_span_from_file(py, &raw.file, &span)
  }
}

#[pymethods]
impl PyCustomValue {
  fn dump(&self, py: Python<'_>) -> PyResult<String> {
    let raw = self.raw.bind(py);
    let raw = raw.borrow();
    let span = raw.span.bind(py).borrow();
    dump_span_from_file(py, &raw.file, &span)
  }
}

// --- Python API ---
#[pyfunction]
#[pyo3(signature = (content, filename = "<string>"))]
fn parse_string(py: Python<'_>, content: &str, filename: &str) -> PyResult<Py<PyFile>> {
  let directives = match parse_strict(content) {
    Ok(directives) => directives,
    Err(errors) => {
      let mut error_items: Vec<Py<PyParseErrorDetail>> =
        Vec::with_capacity(errors.len());
      for err in errors {
        let span = err.span();
        let (start_line, start_col) = offset_to_line_col(content, span.start);
        let (end_line, end_col) = offset_to_line_col(content, span.end);
        let expected = err
          .expected()
          .map(|pat| pat.to_string())
          .collect::<Vec<_>>();
        let found = err.found().map(|tok| tok.to_string());

        let span_py = span_from_offsets(py, span.start, span.end)?;
        error_items.push(Py::new(
          py,
          PyParseErrorDetail {
            filename: filename.to_owned(),
            message: err.to_string(),
            span: span_py,
            start: span.start,
            end: span.end,
            start_line,
            start_col,
            end_line,
            end_col,
            expected,
            found,
          },
        )?);
      }
      let error_list = PyList::new(py, &error_items)?;
      let message = format!(
        "parse failed with {} error(s) in {}",
        error_items.len(),
        filename
      );
      let err = PyErr::new::<ParseError, _>(message);
      err.value(py).setattr("errors", error_list)?;
      err.value(py).setattr("filename", filename)?;
      return Err(err);
    }
  };

  let file = Py::new(
    py,
    PyFile {
      filename: filename.to_owned(),
      content: content.to_owned(),
      directives: Vec::with_capacity(directives.len()),
    },
  )?;

  let mut py_directives = Vec::with_capacity(directives.len());
  for directive in directives {
    py_directives.push(directive_to_py(py, directive, &file)?);
  }

  {
    let mut file_ref = file.bind(py).borrow_mut();
    file_ref.directives = py_directives;
  }

  Ok(file)
}

#[pyfunction]
#[pyo3(signature = (filename))]
fn parse_file(py: Python<'_>, filename: &str) -> PyResult<Py<PyFile>> {
  let content = std::fs::read_to_string(filename).map_err(|err| {
    PyValueError::new_err(format!("failed to read {}: {}", filename, err))
  })?;
  parse_string(py, &content, filename)
}
