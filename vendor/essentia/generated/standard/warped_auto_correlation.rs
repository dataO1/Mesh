/// This algorithm computes the warped auto-correlation of an audio signal. The
/// implementation is an adapted version of K. Schmidt's implementation of the
/// matlab algorithm from the 'warped toolbox' by Aki Harma and Matti Karjalainen
/// found [2]. For a detailed explanation of the algorithm, see [1].
/// This algorithm is only defined for positive lambda =
/// 1.0674*sqrt(2.0*atan(0.00006583*sampleRate)/PI) - 0.1916, thus it will throw an
/// exception when the supplied sampling rate does not pass the requirements.
/// If maxLag is larger than the size of the input array, an exception is thrown.
///
/// References:
///   [1] A. Härmä, M. Karjalainen, L. Savioja, V. Välimäki, U. K. Laine, and
///   J. Huopaniemi, "Frequency-Warped Signal Processing for Audio Applications,"
///   JAES, vol. 48, no. 11, pp. 1011–1031, 2000.
///
///   [2] WarpTB - Matlab Toolbox for Warped DSP
///   http://www.acoustics.hut.fi/software/warp
#[allow(dead_code)]
pub struct WarpedAutoCorrelation<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> WarpedAutoCorrelation<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `maxLag` parameter.
    ///
    /// the maximum lag for which the auto-correlation is computed (inclusive) (must be
    /// smaller than signal size)
    pub fn max_lag(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxLag", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        WarpedAutoCorrelation<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(WarpedAutoCorrelation {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> WarpedAutoCorrelation<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the array to be analyzed
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<WarpedAutoCorrelationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(WarpedAutoCorrelationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for WarpedAutoCorrelation<'a, crate::Initialized> {
    type Output = WarpedAutoCorrelation<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("WarpedAutoCorrelation")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct WarpedAutoCorrelationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> WarpedAutoCorrelationResult<'algorithm, 'result> {
    /// Get the `warpedAutoCorrelation` output from the computation result.
    ///
    /// # Description
    ///
    /// the warped auto-correlation vector
    pub fn warped_auto_correlation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("warpedAutoCorrelation")?)
    }
}
