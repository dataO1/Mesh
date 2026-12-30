/// Computes a Harmonic Pitch Class Profile (HPCP) from the spectral peaks of a
/// signal. HPCP is a k*12 dimensional vector which represents the intensities of
/// the twelve (k==1) semitone pitch classes (corresponsing to notes from A to G#),
/// or subdivisions of these (k>1).
///
/// Exceptions are thrown if "minFrequency", "bandSplitFrequency" and "maxFrequency"
/// are not separated by at least 200Hz from each other, requiring that
/// "maxFrequency" be greater than "bandSplitFrequency" and "bandSplitFrequency" be
/// greater than "minFrequency". Other exceptions are thrown if input vectors have
/// different size, if parameter "size" is not a positive non-zero multiple of 12 or
/// if "windowSize" is less than one hpcp bin (12/size).
///
/// References:
///   [1] T. Fujishima, "Realtime Chord Recognition of Musical Sound: A System
///   Using Common Lisp Music," in International Computer Music Conference
///   (ICMC'99), pp. 464-467, 1999.
///
///   [2] E. Gómez, "Tonal Description of Polyphonic Audio for Music Content
///   Processing," INFORMS Journal on Computing, vol. 18, no. 3, pp. 294–304,
///   2006.
///
///   [3] Harmonic pitch class profiles - Wikipedia, the free encyclopedia,
///   https://en.wikipedia.org/wiki/Harmonic_pitch_class_profiles
#[allow(dead_code)]
pub struct Hpcp<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Hpcp<'a, crate::Initialized> {
    /// Sets the `nonLinear` parameter.
    ///
    /// apply non-linear post-processing to the output (use with normalized='unitMax').
    /// Boosts values close to 1, decreases values close to 0.
    pub fn non_linear(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("nonLinear", value)?;
        Ok(self)
    }
    /// Sets the `referenceFrequency` parameter.
    ///
    /// the reference frequency for semitone index calculation, corresponding to A3 [Hz]
    pub fn reference_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("referenceFrequency", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum frequency that contributes to the HPCP [Hz] (the difference between
    /// the max and split frequencies must not be less than 200.0 Hz)
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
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
    /// Sets the `harmonics` parameter.
    ///
    /// number of harmonics for frequency contribution, 0 indicates exclusive
    /// fundamental frequency contribution
    pub fn harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("harmonics", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum frequency that contributes to the HPCP [Hz] (the difference between
    /// the min and split frequencies must not be less than 200.0 Hz)
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `weightType` parameter.
    ///
    /// type of weighting function for determining frequency contribution
    pub fn weight_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weightType", value)?;
        Ok(self)
    }
    /// Sets the `windowSize` parameter.
    ///
    /// the size, in semitones, of the window used for the weighting
    pub fn window_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowSize", value)?;
        Ok(self)
    }
    /// Sets the `bandSplitFrequency` parameter.
    ///
    /// the split frequency for low and high bands, not used if bandPreset is false [Hz]
    pub fn band_split_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bandSplitFrequency", value)?;
        Ok(self)
    }
    /// Sets the `bandPreset` parameter.
    ///
    /// enables whether to use a band preset
    pub fn band_preset(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bandPreset", value)?;
        Ok(self)
    }
    /// Sets the `normalized` parameter.
    ///
    /// whether to normalize the HPCP vector
    pub fn normalized(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalized", value)?;
        Ok(self)
    }
    /// Sets the `maxShifted` parameter.
    ///
    /// whether to shift the HPCP vector so that the maximum peak is at index 0
    pub fn max_shifted(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxShifted", value)?;
        Ok(self)
    }
    /// Sets the `size` parameter.
    ///
    /// the size of the output HPCP (defines bin resolution, must be a positive nonzero
    /// multiple of 12)
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Hpcp<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Hpcp {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Hpcp<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `magnitudes`: the magnitudes of the spectral peaks
    /// * `frequencies`: the frequencies of the spectral peaks [Hz]
    pub fn compute(
        &mut self,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HpcpResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        Ok(HpcpResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Hpcp<'a, crate::Initialized> {
    type Output = Hpcp<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HPCP")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HpcpResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HpcpResult<'algorithm, 'result> {
    /// Get the `hpcp` output from the computation result.
    ///
    /// # Description
    ///
    /// the resulting harmonic pitch class profile
    pub fn hpcp(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("hpcp")?)
    }
}
