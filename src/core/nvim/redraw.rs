//! Decode batched ext_linegrid calls without cloning the MessagePack payload.
use rmpv::Value;

#[derive(Debug, PartialEq)]
pub enum Redraw<'a> {
    Resize(usize, usize),
    Colors(Option<u32>, Option<u32>),
    Clear,
    Line(&'a [Value]),
    Scroll(&'a [Value]),
    Cursor(u16, u16),
    Highlight(u64, &'a Value),
    Mode(&'a str),
    Busy(bool),
    Flush,
}

fn decode<'a>(name: &str, args: &'a [Value]) -> Option<Redraw<'a>> {
    use Redraw::*;
    Some(match (name, args) {
        ("grid_resize", [_, w, h, ..]) => Resize(w.as_u64()? as usize, h.as_u64()? as usize),
        ("default_colors_set", [fg, bg, ..]) => {
            Colors(fg.as_u64().map(|v| v as u32), bg.as_u64().map(|v| v as u32))
        }
        ("grid_clear", _) => Clear,
        ("grid_line", [_, _, _, _, ..]) => Line(args),
        ("grid_scroll", [_, _, _, _, _, _, ..]) => Scroll(args),
        ("grid_cursor_goto", [_, row, col, ..]) => {
            Cursor(col.as_u64()? as u16, row.as_u64()? as u16)
        }
        ("hl_attr_define", [id, attrs, ..]) => Highlight(id.as_u64()?, attrs),
        ("mode_change", [mode, ..]) => Mode(mode.as_str()?),
        ("busy_start", _) => Busy(true),
        ("busy_stop", _) => Busy(false),
        ("flush", _) => Flush,
        _ => return None,
    })
}

pub fn events(batch: &Value) -> impl Iterator<Item = Redraw<'_>> {
    batch
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|event| {
            let (name, calls) = event.as_array()?.split_first()?;
            Some((name.as_str()?, calls))
        })
        .flat_map(|(name, calls)| {
            calls
                .iter()
                .filter_map(move |call| decode(name, call.as_array()?))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_batched_cursor_order_and_flush_across_unknown_events() {
        use Value::Array;
        let batch = Array(vec![
            Array(vec![
                "grid_cursor_goto".into(),
                Array(vec![1.into(), 2.into(), 3.into()]),
                Array(vec![1.into(), 4.into(), 5.into()]),
            ]),
            Array(vec!["future_event".into(), Array(vec![])]),
            Array(vec!["grid_line".into(), Array(vec![])]),
            Array(vec!["flush".into(), Array(vec![])]),
        ]);
        assert_eq!(
            events(&batch).collect::<Vec<_>>(),
            [Redraw::Cursor(3, 2), Redraw::Cursor(5, 4), Redraw::Flush]
        );
    }
}
