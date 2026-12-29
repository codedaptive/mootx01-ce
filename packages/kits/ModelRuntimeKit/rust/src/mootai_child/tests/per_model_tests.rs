// codechi:test zit
use crate::ModelRuntimeBackend;
use super::super::MootAIFailure;
use super::test_support::*;

fn per_model_death(first_death: &str) {
    let dir = scratch();
    let root = dir.path();
    for id in 1..=40 {
        frames(&[ack(id, "p")], root, &format!("p-{id}"));
        frames(&[ack(id, "q")], root, &format!("q-{id}"));
        frames(&[classified(id, 0.25)], root, &format!("answer-{id}"));
    }
    let script = r#"
        echo "$$ $*" >> "$0/launches"
        while :; do
          set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1)
          [ $# -eq 4 ] || exit 0
          body=$(/bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null)
          id=${body#*\"requestId\":}; id=${id%%[!0-9]*}
          case "$body" in *'"q"'*) model=q ;; *) model=p ;; esac
          echo "$$" >> "$0/$model-pids"
          case "$body" in *'"classifierLoad"'*) kind=classifierLoad ;; *) kind=classify ;; esac
          if [ "$model" = p ] && [ -e "$0/die-$kind" ]; then
            /bin/rm "$0/die-$kind"; exit 1
          fi
          if [ "$kind" = classifierLoad ]; then /bin/cat "$0/$model-$id"; else /bin/cat "$0/answer-$id"; fi
        done
    "#;
    let mootai = supervisor(script, root);
    let mut q = mootai.backend(&descriptor("q"), None).unwrap();
    std::fs::write(root.join(format!("die-{first_death}")), b"").unwrap();
    let _p = mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(mootai.model_child("p").unwrap().classify("p", &request(), &never()).unwrap().scores, scores(0.25));
    let first = std::fs::read_to_string(root.join("launches")).unwrap();
    assert!(first.contains("--start-unit gpu"), "{first}");
    std::fs::write(root.join("die-classify"), b"").unwrap();
    assert_eq!(mootai.model_child("p").unwrap().classify("p", &request(), &never()).unwrap().scores, scores(0.25));
    let second = std::fs::read_to_string(root.join("launches")).unwrap();
    assert!(second.contains("--start-unit cpu"), "{second}");
    std::fs::write(root.join("die-classify"), b"").unwrap();
    let error = mootai.model_child("p").unwrap().classify("p", &request(), &never()).unwrap_err();
    assert!(matches!(error, MootAIFailure::InferenceFailed(ref reason)
        if reason.starts_with("mootai child died on its last unit (cpu):")), "{error:?}");
    assert_eq!(q.classify(&request(), &never()).unwrap().scores, scores(0.25));
    let q_pids = std::fs::read_to_string(root.join("q-pids")).unwrap();
    let mut pids = q_pids.lines();
    let q_pid = pids.next().unwrap();
    assert!(pids.all(|pid| pid == q_pid), "{q_pids}");
    let q_launches: Vec<_> = second.lines().filter(|line| line.split_whitespace().next() == Some(q_pid)).collect();
    assert_eq!(q_launches.len(), 1);
    assert!(!q_launches[0].contains("--start-unit"));
    q.unload();
}

#[test]
fn per_model_death_on_load() { per_model_death("classifierLoad"); }

#[test]
fn per_model_death_on_run() { per_model_death("classify"); }
