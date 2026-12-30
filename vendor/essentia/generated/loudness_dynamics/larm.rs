/// This algorithm estimates the long-term loudness of an audio signal. The LARM
/// model is based on the asymmetrical low-pass filtering of the Peak Program Meter
/// (PPM), combined with Revised Low-frequency B-weighting (RLB) and power mean
/// calculations. LARM has shown to be a reliable and objective loudness estimate of
/// music and speech.
///
/// It accepts a power parameter to define the exponential for computing the
/// power mean. Note that if the parameter's value is 2, this algorithm would be
/// equivalent to RMS and if 1, this algorithm would be the mean of the absolute
/// value.
///
/// References:
///  [1] E. Skovenborg and S. H. Nielsen, "Evaluation of different loudness
///  models with music and speech material,” in The 117th AES Convention, 2004.
#[allow(dead_code)]
pub struct Larm<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Larm<'a, crate::Initialized> {
    /// Sets the `releaseTime` parameter.
    ///
    /// the release time of the first order lowpass in the release phase [ms]
    pub fn release_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("releaseTime", value)?;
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
    /// Sets the `attackTime` parameter.
    ///
    /// the attack time of the first order lowpass in the attack phase [ms]
    pub fn attack_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("attackTime", value)?;
        Ok(self)
    }
    /// Sets the `power` parameter.
    ///
    /// the power used for averaging
    pub fn power(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("power", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Larm<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Larm {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Larm<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LarmResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LarmResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Larm<'a, crate::Initialized> {
    type Output = Larm<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Larm")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LarmResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LarmResult<'algorithm, 'result> {
    /// Get the `larm` output from the computation result.
    ///
    /// # Description
    ///
    /// the LARM loudness estimate [dB]
    pub fn larm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("larm")?)
    }
}
