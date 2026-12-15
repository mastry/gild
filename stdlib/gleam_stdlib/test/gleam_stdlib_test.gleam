import gleeunit

pub fn main() -> Nil {
  gleeunit.main()
}

pub type Target {
  Erlang
  JavaScript
}

pub const current_target = JavaScript
