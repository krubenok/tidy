//! `IncompleteMember`: nothing.

use super::super::prelude::*;

pub(crate) fn print<'a>(_: IncompleteMemberSyntax<'a>, _: &mut Context<'a>) -> Doc<'a> {
  Doc::Text("")
}
