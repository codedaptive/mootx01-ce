use std::process;

pub(crate) fn usage() -> ! {
    eprintln!(
        "usage: stress-test [--seed <0xhex>] [--op <name>] \
         [--kernel <name> | --all] [--out <path>] [--quick]\n\
         \n\
         Ops:     hamming, simhash, or_reduce, all (default: all)\n\
         Kernels: scalar, simd, or use --all to iterate every available\n\
                  kernel (default: --all)\n\
         Output:  --out <path> may be a directory (the binary names the\n\
                  file) or a .json path. Default:\n\
                  apps/moot-math-speedtest/results/{{date}}-{{hw}}/ directory."
    );
    process::exit(2);
}
