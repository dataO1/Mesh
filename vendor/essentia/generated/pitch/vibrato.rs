/// This algorithm detects the presence of vibrato and estimates its parameters
/// given a pitch contour [Hz]. The result is the vibrato frequency in Hz and the
/// extent (peak to peak) in cents. If no vibrato is detected in a frame, the output
/// of both values is zero.
///
/// This algorithm should be given the outputs of a pitch estimator, i.e.
/// PredominantMelody, PitchYinFFT or PitchMelodia and the corresponding sample rate
/// with which it was computed.
///
/// The algorithm is an extended version of the vocal vibrato detection in
/// PerdominantMelody.
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
///
#[allow(dead_code)]
pub struct Vibrato<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Vibrato<'a, crate::Initialized> {
    /// Sets the `maxFrequency` parameter.
    ///
    /// maximum considered vibrato frequency [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `maxExtend` parameter.
    ///
    /// maximum considered vibrato extent [cents]
    pub fn max_extend(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxExtend", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum considered vibrato frequency [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minExtend` parameter.
    ///
    /// minimum considered vibrato extent [cents]
    pub fn min_extend(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minExtend", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sample rate of the input pitch contour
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
    ) -> Result<Vibrato<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Vibrato {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Vibrato<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch`: the pitch trajectory [Hz].
    pub fn compute(
        &mut self,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<VibratoResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pitch", pitch)?;
        Ok(VibratoResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Vibrato<'a, crate::Initialized> {
    type Output = Vibrato<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Vibrato")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct VibratoResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> VibratoResult<'algorithm, 'result> {
    /// Get the `vibratoExtend` output from the computation result.
    ///
    /// # Description
    ///
    /// estimated vibrato extent (or depth) [cents]; zero if no vibrato was detected.
    pub fn vibrato_extend(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("vibratoExtend")?)
    }
    /// Get the `vibratoFrequency` output from the computation result.
    ///
    /// # Description
    ///
    /// estimated vibrato frequency (or speed) [Hz]; zero if no vibrato was detected.
    pub fn vibrato_frequency(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("vibratoFrequency")?)
    }
}
