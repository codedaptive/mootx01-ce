use std::process;

pub(crate) fn usage() -> ! {
    eprintln!(
        "usage: topk-bench [--seed <0xhex>] [--metric <hamming|jaccard>] [--kernel <name>] \
         [--n <comma-list>] [--k <comma-list>] [--out <path>] [--quick]\n\
         \n\
         Defaults:\n\
           N: 256, 1024, 4096, 16384, 65536, 262144, 1048576\n\
           K: 1, 4, 10, 32, 100\n\
         \n\
         Output:  --out <path> is written verbatim as a .json file. Default:\n\
                  apps/moot-math-speedtest/results/{{date}}-{{hw}}/ directory."
    );
    process::exit(2);
}
