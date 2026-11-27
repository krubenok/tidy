//! `IncompleteMember`: nothing.

use super::super::prelude::*;

pub(crate) fn print<'a>(_: IncompleteMemberSyntax<'a>, c: &mut Context<'a>) {
  c.text("")
}
