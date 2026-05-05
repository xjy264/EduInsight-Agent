package com.eduinsight.dto;

import lombok.AllArgsConstructor;
import lombok.Data;
import lombok.NoArgsConstructor;

import java.math.BigDecimal;

@Data
@NoArgsConstructor
@AllArgsConstructor
public class MetricDTO {
    private String name;
    private BigDecimal score;
    private BigDecimal fullScore;
    private BigDecimal scoreRate;
    private Integer questionCount;
    private boolean smallSample;
}
