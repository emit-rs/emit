use std::hint::black_box;

use emit::metric::exp::{self, BucketSet, Distribution};

use crate::{Runner, micro::bench_fmt};

pub fn all(runner: &mut impl Runner) {
    midpoint(runner);
    bucket_set(runner);
    distribution(runner);
}

fn midpoint(runner: &mut impl Runner) {
    for scale in [0, 20] {
        runner.bench(format!("metric/exp_midpoint/scale={scale}"), || {
            exp::midpoint(black_box(1234.5), black_box(scale))
        });
    }
}

fn bucket_set(runner: &mut impl Runner) {
    for size in [1, 16, Distribution::DEFAULT_MAX_BUCKETS] {
        let set = values(size, 1.1)
            .map(|value| (exp::midpoint(value, 20), 17))
            .collect::<BucketSet>();
        assert_eq!(size, set.len());

        let text = set.to_string();

        runner.bench(format!("metric/bucket_set/parse/{size}"), || {
            BucketSet::try_from_str(black_box(&text)).unwrap()
        });
        bench_fmt(runner, format!("metric/bucket_set/fmt/{size}"), &set);
        runner.bench(format!("metric/bucket_set/clone/{size}"), || {
            black_box(&set).clone()
        });
    }
}

fn distribution(runner: &mut impl Runner) {
    // Observing values in a distribution that already has buckets for them
    let observed = values(100, 1.1).collect::<Vec<_>>();
    let mut distribution = Distribution::default();
    for value in &observed {
        distribution.observe(*value);
    }

    let mut next = observed.iter().cycle();
    runner.bench("metric/distribution/observe", || {
        distribution.observe(black_box(*next.next().unwrap()));
    });

    // Filling a new distribution, where the number of distinct values determines how much rescaling is needed
    for distinct in [100, 1000] {
        let observed = values(distinct, 1.01)
            .cycle()
            .take(1000)
            .collect::<Vec<_>>();

        runner.bench_with_setup(
            format!("metric/distribution/fill/values=1000/distinct={distinct}"),
            Distribution::default,
            |mut distribution| {
                for value in &observed {
                    distribution.observe(black_box(*value));
                }
                distribution
            },
        );
    }
}

fn values(n: usize, growth: f64) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| growth.powi(i as i32))
}
