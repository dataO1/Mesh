/// This algorithm outputs a histogram of the most probable bpms assuming the
/// signal has constant tempo given the novelty curve. This algorithm is based
/// on the autocorrelation of the novelty curve (see NoveltyCurve algorithm)
/// and should only be used for signals that have a constant tempo or as a first
/// tempo estimator to be used in conjunction with other algorithms such as
/// BpmHistogram.It is a simplified version of the algorithm described in [1] as,
/// in order to predict the best BPM candidate,  it computes autocorrelation of the
/// entire novelty curve instead of analyzing it on frames and histogramming the
/// peaks over frames.
///
/// References:
///   [1] E. Aylon and N. Wack, "Beat detection using plp," in Music Information
///   Retrieval Evaluation Exchange (MIREX’10), 2010.
#[allow(dead_code)]
pub struct NoveltyCurveFixedBpmEstimator<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NoveltyCurveFixedBpmEstimator<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hopSize used to computeh the novelty curve from the original signal
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `minBpm` parameter.
    ///
    /// the minimum bpm to look for
    pub fn min_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minBpm", value)?;
        Ok(self)
    }
    /// Sets the `tolerance` parameter.
    ///
    /// tolerance (in percentage) for considering bpms to be equal
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `maxBpm` parameter.
    ///
    /// the maximum bpm to look for
    pub fn max_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxBpm", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate original audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NoveltyCurveFixedBpmEstimator<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NoveltyCurveFixedBpmEstimator {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NoveltyCurveFixedBpmEstimator<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `novelty`: the novelty curve of the audio signal
    pub fn compute(
        &mut self,
        novelty: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        NoveltyCurveFixedBpmEstimatorResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("novelty", novelty)?;
        Ok(NoveltyCurveFixedBpmEstimatorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for NoveltyCurveFixedBpmEstimator<'a, crate::Initialized> {
    type Output = NoveltyCurveFixedBpmEstimator<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NoveltyCurveFixedBpmEstimator")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NoveltyCurveFixedBpmEstimatorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NoveltyCurveFixedBpmEstimatorResult<'algorithm, 'result> {
    /// Get the `amplitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitude of each bpm candidate
    pub fn amplitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("amplitudes")?)
    }
    /// Get the `bpms` output from the computation result.
    ///
    /// # Description
    ///
    /// the bpm candidates sorted by magnitude
    pub fn bpms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpms")?)
    }
}
