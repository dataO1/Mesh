/// This algorithm applies a spectral mask to remove a pitched source component
/// from the signal. It computes first an harmonic mask corresponding to the input
/// pitch and applies the mask to the input FFT to remove that pitch. The bin width
/// determines how many spectral bins are masked per harmonic partial.
/// An attenuation value in dB determines the amount of suppression of the pitched
/// component w.r.t the background for the case of muting. A negative attenuation
/// value allows soloing the pitched component.
///
/// References:
#[allow(dead_code)]
pub struct HarmonicMask<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> HarmonicMask<'a, crate::Initialized> {
    /// Sets the `attenuation` parameter.
    ///
    /// attenuation in dB's of the muted pitched component. If value is positive the
    /// pitched component is attenuated (muted), if the value is negative the pitched
    /// component is soloed (i.e. background component is attenuated).
    pub fn attenuation(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("attenuation", value)?;
        Ok(self)
    }
    /// Sets the `binWidth` parameter.
    ///
    /// number of bins per harmonic partials applied to the mask. This will depend on
    /// the internal FFT size
    pub fn bin_width(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binWidth", value)?;
        Ok(self)
    }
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        HarmonicMask<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(HarmonicMask {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> HarmonicMask<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `fft`: the input frame
    /// * `pitch`: an estimate of the fundamental frequency of the signal [Hz]
    pub fn compute(
        &mut self,
        fft: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<HarmonicMaskResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("fft", fft)?;
        self.algorithm.set_input("pitch", pitch)?;
        Ok(HarmonicMaskResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for HarmonicMask<'a, crate::Initialized> {
    type Output = HarmonicMask<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HarmonicMask")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HarmonicMaskResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HarmonicMaskResult<'algorithm, 'result> {
    /// Get the `fft` output from the computation result.
    ///
    /// # Description
    ///
    /// the output frame
    pub fn fft(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fft")?)
    }
}
