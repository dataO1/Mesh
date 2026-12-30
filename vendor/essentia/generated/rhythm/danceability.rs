/// This algorithm estimates danceability of a given audio signal. The algorithm
/// is derived from Detrended Fluctuation Analysis (DFA) described in [1]. The
/// parameters minTau and maxTau are used to define the range of time over which
/// DFA will be performed. The output of this algorithm is the danceability of the
/// audio signal. These values usually range from 0 to 3 (higher values meaning
/// more danceable).
///
/// Exception is thrown when minTau is greater than maxTau.
///
/// References:
///   [1] Streich, S. and Herrera, P., Detrended Fluctuation Analysis of Music
///   Signals: Danceability Estimation and further Semantic Characterization,
///   Proceedings of the AES 118th Convention, Barcelona, Spain, 2005
#[allow(dead_code)]
pub struct Danceability<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Danceability<'a, crate::Initialized> {
    /// Sets the `maxTau` parameter.
    ///
    /// maximum segment length to consider [ms]
    pub fn max_tau(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxTau", value)?;
        Ok(self)
    }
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
    /// Sets the `tauMultiplier` parameter.
    ///
    /// multiplier to increment from min to max tau
    pub fn tau_multiplier(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tauMultiplier", value)?;
        Ok(self)
    }
    /// Sets the `minTau` parameter.
    ///
    /// minimum segment length to consider [ms]
    pub fn min_tau(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTau", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Danceability<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Danceability {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Danceability<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DanceabilityResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(DanceabilityResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Danceability<'a, crate::Initialized> {
    type Output = Danceability<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Danceability")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DanceabilityResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DanceabilityResult<'algorithm, 'result> {
    /// Get the `dfa` output from the computation result.
    ///
    /// # Description
    ///
    /// the DFA exponent vector for considered segment length (tau) values
    pub fn dfa(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dfa")?)
    }
    /// Get the `danceability` output from the computation result.
    ///
    /// # Description
    ///
    /// the danceability value. Normal values range from 0 to ~3. The higher, the more
    /// danceable.
    pub fn danceability(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("danceability")?)
    }
}
