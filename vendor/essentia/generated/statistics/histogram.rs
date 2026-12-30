/// This algorithm computes a histogram. Values outside the range are ignored
#[allow(dead_code)]
pub struct Histogram<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Histogram<'a, crate::Initialized> {
    /// Sets the `numberBins` parameter.
    ///
    /// the number of bins
    pub fn number_bins(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBins", value)?;
        Ok(self)
    }
    /// Sets the `minValue` parameter.
    ///
    /// the min value of the histogram
    pub fn min_value(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minValue", value)?;
        Ok(self)
    }
    /// Sets the `maxValue` parameter.
    ///
    /// the max value of the histogram
    pub fn max_value(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxValue", value)?;
        Ok(self)
    }
    /// Sets the `normalize` parameter.
    ///
    /// the normalization setting.
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Histogram<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Histogram {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Histogram<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HistogramResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(HistogramResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Histogram<'a, crate::Initialized> {
    type Output = Histogram<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Histogram")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HistogramResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HistogramResult<'algorithm, 'result> {
    /// Get the `histogram` output from the computation result.
    ///
    /// # Description
    ///
    /// the values in the equally-spaced bins
    pub fn histogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("histogram")?)
    }
    /// Get the `binEdges` output from the computation result.
    ///
    /// # Description
    ///
    /// the edges of the equally-spaced bins. Size is _histogram.size() + 1
    pub fn bin_edges(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("binEdges")?)
    }
}
