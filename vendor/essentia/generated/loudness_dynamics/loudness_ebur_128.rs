/// This algorithm computes the EBU R128 loudness descriptors of an audio signal.
///
/// - The input stereo signal is preprocessed with a K-weighting filter [2] (see
/// LoudnessEBUR128Filter algorithm), composed of two stages: a shelving filter and
/// a high-pass filter (RLB-weighting curve).
/// - Momentary loudness is computed by integrating the sum of powers over a sliding
/// rectangular window of 400 ms. The measurement is not gated.
/// - Short-term loudness is computed by integrating the sum of powers over a
/// sliding rectangular window of 3 seconds. The measurement is not gated.
/// - Integrated loudness is a loudness value averaged over an arbitrary long time
/// interval with gating of 400 ms blocks with two thresholds [2].
///   - Absolute 'silence' gating threshold at -70 LUFS for the computation of the
/// absolute-gated loudness level.
///   - Relative gating threshold, 10 LU below the absolute-gated loudness level.
/// - Loudness range is computed from short-term loudness values. It is defined as
/// the difference between the estimates of the 10th and 95th percentiles of the
/// distribution of the loudness values with applied gating [3].
///   - Absolute 'silence' gating threshold at -70 LUFS for the computation of the
/// absolute-gated loudness level.
///   - Relative gating threshold, -20 LU below the absolute-gated loudness level.
///
/// References:
///   [1] EBU Tech 3341-2011. "Loudness Metering: 'EBU Mode' metering to supplement
///   loudness normalisation in accordance with EBU R 128"
///
///   [2] ITU-R BS.1770-2. "Algorithms to measure audio programme loudness and true-
/// peak audio level"
///
///   [3] EBU Tech Doc 3342-2011. "Loudness Range: A measure to supplement loudness
///   normalisation in accordance with EBU R 128"
///
///   [4] https://tech.ebu.ch/loudness
///
///   [5] https://en.wikipedia.org/wiki/EBU_R_128
///
///   [6] https://en.wikipedia.org/wiki/LKFS
#[allow(dead_code)]
pub struct LoudnessEbur128<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LoudnessEbur128<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the loudness is computed [s]
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `startAtZero` parameter.
    ///
    /// start momentary/short-term loudness estimation at time 0 (zero-centered loudness
    /// estimation windows) if true; otherwise start both windows at time 0 (time
    /// positions for momentary and short-term values will not be syncronized)
    pub fn start_at_zero(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startAtZero", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        LoudnessEbur128<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LoudnessEbur128 {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LoudnessEbur128<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input stereo audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorStereoSample,
        >,
    ) -> Result<LoudnessEbur128Result<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LoudnessEbur128Result {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LoudnessEbur128<'a, crate::Initialized> {
    type Output = LoudnessEbur128<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LoudnessEBUR128")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LoudnessEbur128Result<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LoudnessEbur128Result<'algorithm, 'result> {
    /// Get the `shortTermLoudness` output from the computation result.
    ///
    /// # Description
    ///
    /// short-term loudness (over 3 seconds) (LUFS)
    pub fn short_term_loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("shortTermLoudness")?)
    }
    /// Get the `momentaryLoudness` output from the computation result.
    ///
    /// # Description
    ///
    /// momentary loudness (over 400ms) (LUFS)
    pub fn momentary_loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("momentaryLoudness")?)
    }
    /// Get the `integratedLoudness` output from the computation result.
    ///
    /// # Description
    ///
    /// integrated loudness (overall) (LUFS)
    pub fn integrated_loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("integratedLoudness")?)
    }
    /// Get the `loudnessRange` output from the computation result.
    ///
    /// # Description
    ///
    /// loudness range over an arbitrary long time interval [3] (dB, LU)
    pub fn loudness_range(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudnessRange")?)
    }
}
