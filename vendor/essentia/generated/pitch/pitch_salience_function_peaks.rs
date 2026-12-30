/// This algorithm computes the peaks of a given pitch salience function.
///
/// This algorithm is intended to receive its "salienceFunction" input from the
/// PitchSalienceFunction algorithm. The peaks are detected using PeakDetection
/// algorithm. The outputs are two arrays of bin numbers and salience values
/// corresponding to the peaks.
///
/// References:
///   [1] Salamon, J., & Gómez E. (2012).  Melody Extraction from Polyphonic Music
/// Signals using Pitch Contour Characteristics.
///  IEEE Transactions on Audio, Speech and Language Processing. 20(6), 1759-
/// 1770.
#[allow(dead_code)]
pub struct PitchSalienceFunctionPeaks<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchSalienceFunctionPeaks<'a, crate::Initialized> {
    /// Sets the `binResolution` parameter.
    ///
    /// salience function bin resolution [cents]
    pub fn bin_resolution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binResolution", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum frequency to evaluate (ignore peaks above) [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `referenceFrequency` parameter.
    ///
    /// the reference frequency for Hertz to cent convertion [Hz], corresponding to the
    /// 0th cent bin
    pub fn reference_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("referenceFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum frequency to evaluate (ignore peaks below) [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchSalienceFunctionPeaks<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchSalienceFunctionPeaks {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchSalienceFunctionPeaks<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `salience_function`: the array of salience function values corresponding to
    /// cent frequency bins
    pub fn compute(
        &mut self,
        salience_function: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<
        PitchSalienceFunctionPeaksResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("salience_function", salience_function)?;
        Ok(PitchSalienceFunctionPeaksResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchSalienceFunctionPeaks<'a, crate::Initialized> {
    type Output = PitchSalienceFunctionPeaks<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchSalienceFunctionPeaks")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchSalienceFunctionPeaksResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchSalienceFunctionPeaksResult<'algorithm, 'result> {
    /// Get the `salienceBins` output from the computation result.
    ///
    /// # Description
    ///
    /// the cent bins corresponding to salience function peaks
    pub fn salience_bins(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("salienceBins")?)
    }
    /// Get the `salienceValues` output from the computation result.
    ///
    /// # Description
    ///
    /// the values of salience function peaks
    pub fn salience_values(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("salienceValues")?)
    }
}
