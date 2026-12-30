/// This algorithm estimates beat positions given an onset detection function.
/// The detection function is partitioned into 6-second frames with a 1.5-second
/// increment, and the autocorrelation is computed for each frame, and is weighted
/// by a tempo preference curve [2]. Periodicity estimations are done frame-wisely,
/// searching for the best match with the Viterbi algorith [3]. The estimated
/// periods are then passed to the probabilistic beat tracking algorithm [1], which
/// computes beat positions.
///
/// Note that the input values of the onset detection functions must be non-negative
/// otherwise an exception is thrown. Parameter "maxTempo" should be 20bpm larger
/// than "minTempo", otherwise an exception is thrown.
///
/// References:
///   [1] Degara, N., Rua, E. A., Pena, A., Torres-Guijarro, S., Davies, M. E., &
/// Plumbley, M. D. (2012). Reliability-informed beat tracking of musical signals.
/// Audio, Speech, and Language Processing, IEEE Transactions on, 20(1), 290-301.
///   [2] Davies, M. E., & Plumbley, M. D. (2007). Context-dependent beat tracking
/// of musical audio. Audio, Speech, and Language Processing, IEEE Transactions on,
/// 15(3), 1009-1020.
///   [3] Stark, A. M., Davies, M. E., & Plumbley, M. D. (2009, September). Real-
/// time beatsynchronous analysis of musical audio. In 12th International Conference
/// on Digital Audio Effects (DAFx-09), Como, Italy.
#[allow(dead_code)]
pub struct TempoTapDegara<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TempoTapDegara<'a, crate::Initialized> {
    /// Sets the `resample` parameter.
    ///
    /// use upsampling of the onset detection function (may increase accuracy)
    pub fn resample(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("resample", value)?;
        Ok(self)
    }
    /// Sets the `minTempo` parameter.
    ///
    /// slowest tempo allowed to be detected [bpm]
    pub fn min_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTempo", value)?;
        Ok(self)
    }
    /// Sets the `maxTempo` parameter.
    ///
    /// fastest tempo allowed to be detected [bpm]
    pub fn max_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxTempo", value)?;
        Ok(self)
    }
    /// Sets the `sampleRateODF` parameter.
    ///
    /// the sampling rate of the onset detection function [Hz]
    pub fn sample_rate_odf(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRateODF", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TempoTapDegara<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TempoTapDegara {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TempoTapDegara<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `onset_detections`: the input frame-wise vector of onset detection values
    pub fn compute(
        &mut self,
        onset_detections: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<TempoTapDegaraResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("onset_detections", onset_detections)?;
        Ok(TempoTapDegaraResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TempoTapDegara<'a, crate::Initialized> {
    type Output = TempoTapDegara<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TempoTapDegara")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TempoTapDegaraResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TempoTapDegaraResult<'algorithm, 'result> {
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    /// the list of resulting ticks [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
}
