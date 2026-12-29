use super::assert_close;
use rcompat_locfit::{LocalFit, LocalRegressionConfig, PredictionMethod};

#[test]
fn generic_constant_fit_predicts_constant() {
    let x = [-2.0, -1.0, 0.0, 1.0, 2.0];
    let y = [7.25; 5];
    let fit = LocalFit::fit(&x, &y, None, LocalRegressionConfig::default()).unwrap();
    assert_close(fit.predict_one(0.3).unwrap(), 7.25, 1e-10);
}

#[test]
fn tied_predictors_keep_input_order_during_weighted_reduction() {
    // The two large terms cancel exactly only if summed before the unit term.
    let large = 2.0_f64.powi(55);
    let x = [1.0, 1.0, 0.0, -2.0, 2.0];
    let y = [large, -large, 1.0, 9.0, 9.0];
    let config = LocalRegressionConfig {
        alpha: 0.8,
        degree: 0,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&x, &y, None, config).unwrap();
    // At bandwidth 2, the weights at x = 1 are each (7/8)^3.
    assert_eq!(fit.predict_one(0.0).unwrap(), 256.0 / 599.0);
}

#[test]
fn batch_cutoffs_keep_the_same_fits_as_individual_queries() {
    let x = [1.0, -3.0, 0.0, 1.0, 2.0, -1.0, 1.0, 5.0];
    let y = [7.0, 3.0, 0.0, 8.0, 1.0, -4.0, -7.0, 2.0];
    let queries = x.repeat(4);
    for alpha in [0.1, 0.5, 1.0] {
        let config = LocalRegressionConfig {
            alpha,
            min_points: 1,
            ..LocalRegressionConfig::default()
        };
        let fit = LocalFit::fit(&x, &y, None, config).unwrap();
        let expected: Vec<_> = queries
            .iter()
            .map(|&q| fit.predict_one(q).unwrap())
            .collect();
        assert_eq!(fit.predict(&queries).unwrap(), expected);
        assert_eq!(
            fit.predict(&[1.0; 32]).unwrap(),
            vec![fit.predict_one(1.0).unwrap(); 32]
        );
    }
}

#[test]
fn degree_downgrade_reselects_the_bandwidth() {
    let config = LocalRegressionConfig {
        alpha: 0.1,
        min_points: 1,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&[2.0, 0.0, 1.0], &[9.0, 3.0, 7.0], None, config).unwrap();
    assert_eq!(fit.predict_one_with_derivative(0.0).unwrap(), (3.0, 0.0));
}

#[test]
fn generic_linear_fit_predicts_line() {
    let x = [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0];
    let y: Vec<_> = x.iter().map(|&x| 2.0 * x + 1.5).collect();
    let config = LocalRegressionConfig {
        alpha: 1.0,
        degree: 1,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&x, &y, None, config).unwrap();
    assert_close(fit.predict_one(0.75).unwrap(), 3.0, 1e-10);
}

#[test]
fn generic_linear_fit_reports_local_slope() {
    let x = [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0];
    let y: Vec<_> = x.iter().map(|&x| 2.0 * x + 1.5).collect();
    let config = LocalRegressionConfig {
        alpha: 1.0,
        degree: 1,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&x, &y, None, config).unwrap();
    let (value, slope) = fit.predict_one_with_derivative(0.75).unwrap();
    assert_close(value, 3.0, 1e-10);
    assert_close(slope, 2.0, 1e-10);
}

#[test]
fn hermite_prediction_preserves_exact_line() {
    let x: Vec<_> = (0..120).map(|index| index as f64 / 10.0).collect();
    let y: Vec<_> = x.iter().map(|&x| -0.5 * x + 2.0).collect();
    let config = LocalRegressionConfig {
        alpha: 0.7,
        degree: 1,
        prediction_method: PredictionMethod::LocfitHermiteApprox,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&x, &y, None, config).unwrap();
    assert_close(fit.predict_one(-2.0).unwrap(), 3.0, 1e-10);
    assert_close(fit.predict_one(3.25).unwrap(), 0.375, 1e-10);
    assert_close(fit.predict_one(13.0).unwrap(), -4.5, 1e-10);
}

#[test]
fn generic_quadratic_fit_predicts_quadratic_near_training_range() {
    let x = [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0];
    let y: Vec<_> = x.iter().map(|&x| 0.5 * x * x - 2.0 * x + 4.0).collect();
    let config = LocalRegressionConfig {
        alpha: 1.0,
        degree: 2,
        ..LocalRegressionConfig::default()
    };
    let fit = LocalFit::fit(&x, &y, None, config).unwrap();
    assert_close(fit.predict_one(0.5).unwrap(), 3.125, 1e-10);
}

#[test]
fn ordered_neighborhoods_keep_ties_and_slopes() {
    let x = [
        -30.0, -20.0, -2.0, -1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 20.0, 30.0,
    ];
    let y = [0.0, 0.0, 8.0, 3.0, 2.0, 7.0, 1.0, 1.0, -4.0, 2.0, 0.0, 0.0];
    // Swapping two distant points forces distance selection without
    // changing the reduction order in any of the neighborhoods below.
    let mut unordered = x;
    unordered.swap(0, 1);
    for alpha in [0.35, 0.5, 0.7] {
        let config = LocalRegressionConfig {
            alpha,
            ..LocalRegressionConfig::default()
        };
        let ordered = LocalFit::fit(&x, &y, None, config.clone()).unwrap();
        let reference = LocalFit::fit(&unordered, &y, None, config).unwrap();
        let queries = [-1.0, -0.25, 0.0, 0.4, 1.0];
        for q in queries {
            assert_eq!(
                ordered.predict_one_with_derivative(q).unwrap(),
                reference.predict_one_with_derivative(q).unwrap()
            );
        }
        let batch = queries.repeat(4);
        assert_eq!(
            ordered.predict(&batch).unwrap(),
            reference.predict(&batch).unwrap()
        );
    }
}
