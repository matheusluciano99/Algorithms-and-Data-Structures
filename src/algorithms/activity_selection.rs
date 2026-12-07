// A ideia é olhar para o final, porque uma tarefa só pode iniciar quando o fim "não está ocupado". Então, ao fazer um sort pelo fim da atividade, da pra organizar de boa.
#[derive(Ord, PartialEq, PartialOrd, Eq)]
struct Activity {
    start: i64,
    end: i64,
}

fn max_activities(activities: &[Activity]) -> usize {
    let mut sorted_activities: Vec<_> = activities.iter().collect();
    sorted_activities.sort_by_key(|activity| activity.end);

    let mut quantity = 0;
    let mut last_end = -1;

    for activity in sorted_activities{
        if activity.start >= last_end {
            quantity += 1;
            last_end = activity.end;
        }
    }
    quantity
}