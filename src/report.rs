use std::io::{self, Write};

use crate::domain::{
    ActiviteDuDepot, GrilleDActivite, JourneeDActivite, SemaineDActivite, SemaineIso,
};

use crate::labels::{
    DAY_LABEL_WIDTH, NO_ACTIVITY, NO_COMMITS, blank_when_zero, cells, line_of_commit, padded,
    printable, title_of, title_of_chantier, width_of_row_names,
};

const NAME_MARGIN: usize = 2;

const TOTAL: &str = "Total";

pub fn write(
    output: &mut impl Write,
    grid: &GrilleDActivite,
    week: &SemaineDActivite,
) -> io::Result<()> {
    write_grid(output, grid)?;
    writeln!(output, "\n{}\n", title_of(week))?;

    for day in week.daily_breakdown() {
        write_day(output, &day)?;
    }

    Ok(())
}

fn write_grid(output: &mut impl Write, grid: &GrilleDActivite) -> io::Result<()> {
    if grid.is_empty() {
        return writeln!(output, "{NO_ACTIVITY}");
    }

    let width = width_of_row_names(grid, TOTAL) + NAME_MARGIN;
    let labels = grid.weeks().iter().map(SemaineIso::short_label);
    write_row(output, &padded("", width), labels)?;

    for depot in grid.depots() {
        let counts = grid
            .weeks()
            .iter()
            .map(|week| blank_when_zero(grid.commit_count(depot, *week)));
        write_row(output, &padded(&printable(depot.name()), width), counts)?;
    }

    let totals = grid
        .weeks()
        .iter()
        .map(|week| blank_when_zero(grid.week_total(*week)));
    write_row(output, &padded(TOTAL, width), totals)
}

fn write_row(
    output: &mut impl Write,
    title: &str,
    contents: impl Iterator<Item = String>,
) -> io::Result<()> {
    writeln!(
        output,
        "{}",
        format!("{title}{}", cells(contents)).trim_end()
    )
}

fn write_day(output: &mut impl Write, day: &JourneeDActivite) -> io::Result<()> {
    let label = padded(&day.label(), DAY_LABEL_WIDTH);

    if day.is_empty() {
        return writeln!(output, "{label}  {NO_COMMITS}");
    }

    writeln!(output, "{label}  {}", day.commit_count())?;

    for activity in day.activities() {
        write_activity(output, activity)?;
    }

    Ok(())
}

fn write_activity(output: &mut impl Write, activity: &ActiviteDuDepot) -> io::Result<()> {
    writeln!(
        output,
        "  {}  {}",
        printable(activity.depot().name()),
        activity.commit_count(),
    )?;

    for chantier in activity.chantiers() {
        writeln!(
            output,
            "    {} · {} · {}",
            title_of_chantier(chantier),
            chantier.dominant_nature().label(),
            chantier.commit_count(),
        )?;
    }

    for commit in activity.commits() {
        writeln!(output, "      {}", line_of_commit(commit))?;
    }

    Ok(())
}
